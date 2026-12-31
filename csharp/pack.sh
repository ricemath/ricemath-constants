#!/usr/bin/env bash
# Pack the native libraries and replay the existing console tests from the local NuGet package.
# Usage: csharp/pack.sh [native-dir], containing <rid>/native/<library file>.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_CONSTANTS_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.Constants.csproj)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version differs from Cargo.toml" >&2; exit 1; }

native="${1:-}"
if [ -z "$native" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_constants_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_constants_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_constants_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_constants_capi.dylib ;;
    MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_constants_capi.dll ;;
    *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/local-native"
  python3 -I - "$native" <<'PY'
import pathlib
import shutil
import sys
path = pathlib.Path(sys.argv[1])
if path.exists():
    shutil.rmtree(path)
PY
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"
# MSBuild and generated XML need native Windows paths on the Windows bash runner.
if command -v cygpath >/dev/null 2>&1; then
  native=$(cygpath -am "$native")
  out=$(cygpath -am "$out")
fi
python3 -I - "$out" <<'PY'
import pathlib
import shutil
import sys
out = pathlib.Path(sys.argv[1])
for name in ("pkg", "pkgtest", "pkgcache"):
    path = out / name
    if path.exists():
        shutil.rmtree(path)
PY
mkdir -p "$out/pkg" "$out/pkgtest"
dotnet pack csharp/src/RiceMath.Constants.csproj -c Release -p:NativeDir="$native" -p:PackageOutputPath="$out/pkg" -warnaserror
nupkg="$out/pkg/RiceMath.Constants.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

python3 -I - "$nupkg" "$version" "$native" <<'PY'
import pathlib
import sys
import xml.etree.ElementTree as ET
import zipfile

nupkg, version, native = sys.argv[1:4]
def need(condition, message):
    if not condition:
        sys.exit("csharp/pack.sh: package check failed: " + message)

with zipfile.ZipFile(nupkg) as package:
    names = package.namelist()
    root = ET.fromstring(package.read(next(n for n in names if n.endswith(".nuspec"))))
    ns = {"n": root.tag.partition("}")[0].removeprefix("{")}
    metadata = root.find("n:metadata", ns)
    def field(name):
        return metadata.find("n:" + name, ns)
    for name, expected in {
        "id": "RiceMath.Constants", "version": version, "authors": "Kevin J. Rice",
        "license": "MIT OR Apache-2.0",
        "readme": "README.md",
    }.items():
        need(field(name) is not None and field(name).text == expected, name)
    need(field("projectUrl").text.rstrip("/") == "https://ricemath.com", "project url")
    need(field("license").get("type") == "expression", "licence expression")
    need(field("repository").get("url") == "https://github.com/ricemath/ricemath-constants", "repository url")
    need(bool(field("description").text) and bool(field("tags").text), "description and tags")
    need(not metadata.findall(".//n:dependency", ns), "no package dependency")
    need("README.md" in names, "readme")
    need(any(n.endswith("/RiceMath.Constants.xml") for n in names), "XML documentation")
    expected_files = {
        "linux-x64": "libricemath_constants_capi.so",
        "linux-arm64": "libricemath_constants_capi.so",
        "osx-x64": "libricemath_constants_capi.dylib",
        "osx-arm64": "libricemath_constants_capi.dylib",
        "win-x64": "ricemath_constants_capi.dll",
    }
    staged = list(pathlib.Path(native).iterdir())
    need(bool(staged), "at least one native platform")
    wanted = set()
    for platform in staged:
        need(platform.name in expected_files, "supported platform " + platform.name)
        library = platform / "native" / expected_files[platform.name]
        need(library.is_file(), "native file " + str(library))
        need(list((platform / "native").iterdir()) == [library], "one native file per platform")
        entry = f"runtimes/{platform.name}/native/{library.name}"
        wanted.add(entry)
        need(entry in names and package.read(entry) == library.read_bytes(), "native contents " + entry)
    need({n for n in names if n.startswith("runtimes/")} == wanted, "exact native file set")
print("NuGet package: metadata, readme, native files and version " + version + " agree")
PY

# Generate current Rust results rather than reuse a result from an earlier build.
tsv="$out/rust_results.tsv"
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-constants-wasm --example rust_results > "$tsv"
cp csharp/tests/*.cs "$out/pkgtest/"
cat > "$out/pkgtest/PackageReplay.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>RiceMath.Constants.PackageTests</AssemblyName>
    <RootNamespace>RiceMath.Constants.Tests</RootNamespace>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <LangVersion>latest</LangVersion>
    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <RestorePackagesPath>$out/pkgcache</RestorePackagesPath>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="RiceMath.Constants" Version="$version" />
  </ItemGroup>
</Project>
XML
dotnet restore "$out/pkgtest" --source "$out/pkg"
dotnet build "$out/pkgtest" --no-restore -o "$out/pkgtest/out"
RUST_RESULTS="$tsv" dotnet "$out/pkgtest/out/RiceMath.Constants.PackageTests.dll"
