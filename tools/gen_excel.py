"""Write excel/functions.json, excel/manifest.xml, excel/src/registry.ts and excel/README.md.

Source: wasm/js/index.d.ts (the public functions) and docs/pages/functions.md (plain words).
Use --check to compare the files on disk with the generated text (the gate does this).
"""
import json
import re
import sys
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAMESPACE = "RICEMATH.CONSTANTS"
VERSION = "0.1.0"
BASE_URL = "https://localhost:3000"

<<<<<<< HEAD
# Buffer APIs mutate caller-owned output; worksheet functions return cell values.
# Keep each public name here so the generated page accounts for every export.
NOT_CALLABLE: dict[str, str] = dict.fromkeys(
    ("valueBatch", "uncertaintyBatch", "relativeUncertaintyBatch",
     "valueInBatch", "changeInSigmaBatch"),
    "This call writes into a caller-owned Float64Array, which a worksheet cannot supply. "
    "Use the scalar worksheet function with a range of constant identifiers instead.",
)
=======
# Public functions that Excel cannot call, with the reason that the page prints.
NOT_CALLABLE: dict[str, str] = {
    "load": "Initializes the WebAssembly module; it has no worksheet result.",
}
>>>>>>> 746f17293635938036f2ec958ea12ca9e968e45c

def snake(camel: str) -> str:
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), camel)


def parse_types(text: str):
    """Yield (name, [(arg, type)], return type, doc) for each exported function."""
    pattern = re.compile(r"/\*\* (.*?) \*/\nexport function (\w+)\((.*?)\): ([^;]+);")
    for doc, name, args, ret in pattern.findall(text):
        params = []
        for part in filter(None, (a.strip() for a in args.split(","))):
            arg, typ = (s.strip() for s in part.split(":"))
            params.append((arg, typ))
        yield name, params, ret.strip(), doc


def parse_pages(text: str):
    """Map the snake name of a function to (description, units)."""
    result = {}
    for block in re.split(r"\n## ", text)[1:]:
        head, _, body = block.partition("\n")
        names = re.findall(r"`([a-z_]+)`", head)
        paragraphs = [p for p in body.strip().split("\n\n") if p.strip()]
        description = ""
        for p in paragraphs:
            if not p.startswith(("`", "- ")):
                description = " ".join(p.split())
                break
        units = re.search(r"- Units: (.*?)\. Valid range", " ".join(body.split()))
        for n in names:
            result[n] = (description, units.group(1) if units else "")
    return result


def functions():
    dts = (ROOT / "wasm/js/index.d.ts").read_text()
    pages = parse_pages((ROOT / "docs/pages/functions.md").read_text())
    out = []
    for name, params, ret, doc in parse_types(dts):
        if name in NOT_CALLABLE:
            continue
        key = snake(name)
        base = key[:-2] if key.endswith("_u") and key[:-2] in pages else key
        description, units = pages.get(base, (doc, ""))
        if key.endswith("_u") and base != key:
            description = f"The value and the standard uncertainty of {base}, as two cells: {units or 'see the unit'}."
        out.append({
            "js": name, "id": key.upper(), "params": params, "ret": ret,
            "doc": doc, "description": description, "units": units,
        })
    return out


def kind_of(ret: str) -> str:
    """scalar: one value for one input. row: one row of cells. column: a column of cells."""
    if ret == "Measured":
        return "row"
    if ret.endswith("[]"):
        return "column"
    return "scalar"


def json_type(typ: str) -> str:
    return {"number": "number", "string": "string", "boolean": "boolean"}.get(typ, "any")


PARAM_WORDS = {
    "c": "A constant: its index (a number) or its key, symbol or name as text, or a range of them.",
    "text": "Text to look for.",
    "year": "Year of the adjustment (2010, 2014 or 2022).",
    "fromYear": "Year of the earlier adjustment.",
    "toYear": "Year of the later adjustment.",
}


def build_json(funcs):
    items = []
    for f in funcs:
        params = []
        for arg, typ in f["params"]:
            p = {"name": arg, "description": PARAM_WORDS[arg], "type": json_type(typ)}
            if arg == "c":
                p["type"] = "any"
                p["dimensionality"] = "matrix"
            params.append(p)
        kind = kind_of(f["ret"])
        has_range = any(a == "c" for a, _ in f["params"])
        result = {"type": "number" if f["ret"] in ("Measured", "number[]") else json_type(f["ret"])}
        if kind != "scalar" or has_range:
            result["dimensionality"] = "matrix"
        items.append({
            "id": f["id"], "name": f["id"], "description": f["description"],
            "helpUrl": "https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md",
            "parameters": params, "result": result,
        })
    return json.dumps({"allowErrorForDataTypeAny": True, "functions": items}, indent=2) + "\n"


def build_registry(funcs):
    lines = [
        "// Written by tools/gen_excel.py. Do not edit.",
        "import * as lib from '../../wasm/js/index.js';",
        "import type { Entry } from './runtime.ts';",
        "",
        "export const registry: Entry[] = [",
    ]
    for f in funcs:
        args = ", ".join(f"'{a}'" for a, _ in f["params"])
        range_ = "true" if any(a == "c" for a, _ in f["params"]) else "false"
        lines.append(
            f"  {{ id: '{f['id']}', args: [{args}], kind: '{kind_of(f['ret'])}', range: {range_}, "
            f"call: lib.{f['js']} as Entry['call'] }},")
    lines += ["];", ""]
    return "\n".join(lines)


def build_manifest(funcs):
    guid = uuid.uuid5(uuid.NAMESPACE_URL, "ricemath-constants-excel")
    return f"""<?xml version="1.0" encoding="UTF-8"?>
<OfficeApp xmlns="http://schemas.microsoft.com/office/appforoffice/1.1"
  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
  xmlns:bt="http://schemas.microsoft.com/office/officeappbasictypes/1.0"
  xmlns:ov="http://schemas.microsoft.com/office/taskpaneappversionoverrides"
  xsi:type="TaskPaneApp">
  <Id>{guid}</Id>
  <Version>{VERSION}.0</Version>
  <ProviderName>ricemath</ProviderName>
  <DefaultLocale>en-US</DefaultLocale>
  <DisplayName DefaultValue="ricemath constants"/>
  <Description DefaultValue="Physical constants of the CODATA adjustments as Excel functions ({len(funcs)} functions)."/>
  <Hosts><Host Name="Workbook"/></Hosts>
  <DefaultSettings><SourceLocation DefaultValue="{BASE_URL}/taskpane.html"/></DefaultSettings>
  <Permissions>ReadWriteDocument</Permissions>
  <VersionOverrides xmlns="http://schemas.microsoft.com/office/taskpaneappversionoverrides" xsi:type="VersionOverridesV1_0">
    <Hosts>
      <Host xsi:type="Workbook">
        <AllFormFactors>
          <ExtensionPoint xsi:type="CustomFunctions">
            <Script><SourceLocation resid="Functions.Script.Url"/></Script>
            <Page><SourceLocation resid="Functions.Page.Url"/></Page>
            <Metadata><SourceLocation resid="Functions.Metadata.Url"/></Metadata>
            <Namespace resid="Functions.Namespace"/>
          </ExtensionPoint>
        </AllFormFactors>
      </Host>
    </Hosts>
    <Resources>
      <bt:Urls>
        <bt:Url id="Functions.Script.Url" DefaultValue="{BASE_URL}/functions.js"/>
        <bt:Url id="Functions.Metadata.Url" DefaultValue="{BASE_URL}/functions.json"/>
        <bt:Url id="Functions.Page.Url" DefaultValue="{BASE_URL}/functions.html"/>
      </bt:Urls>
      <bt:ShortStrings>
        <bt:String id="Functions.Namespace" DefaultValue="{NAMESPACE}"/>
      </bt:ShortStrings>
    </Resources>
  </VersionOverrides>
</OfficeApp>
"""


def build_readme(funcs):
    named = [f for f in funcs if not f["params"] or f["js"].endswith("U") and not f["params"]]
    rows = []
    for f in funcs:
        ins = ", ".join(f"`{a}`" for a, _ in f["params"]) or "none"
        kind = kind_of(f["ret"])
        result = {"scalar": "one cell", "row": "two cells in a row: value, standard uncertainty",
                  "column": "a column of cells"}[kind]
        rows.append(f"### `={NAMESPACE}.{f['id']}({', '.join(a for a, _ in f['params'])})`\n\n"
                    f"{f['description']}\n\n- Inputs: {ins}.\n- Units: {f['units'] or 'see the unit of the constant'}.\n"
                    f"- Result: {result}.\n")
    reasons = "\n".join(f"- `{k}`: {v}" for k, v in NOT_CALLABLE.items()) or \
        "Every public function of the library has an Excel function. There is none that Excel cannot call."
    del named
    return f"""# ricemath constants for Excel

{LANGUAGE_LINE}

Physical constants of the CODATA adjustments, as Excel functions.
Each value has its standard uncertainty, its unit and an exact flag.
The functions run on your computer. They need no network.

## Install

1. Build the add-in files: `npm install` and `npm run build` in this folder.
2. Serve the files over HTTPS on `{BASE_URL}`.
3. In Excel choose Insert, My Add-ins, Upload My Add-in. Pick `manifest.xml`.

The functions appear with the prefix `{NAMESPACE}.`.

## Example

Type this in a cell:

```
={NAMESPACE}.VALUE("speed_of_light")
```

The cell shows `299792458`.
The next formula gives two cells, the value and the standard uncertainty of the Planck constant:

```
={NAMESPACE}.MEASURED("planck")
```

The cells show `6.62607015E-34` and `0`.
The Planck constant is exact, so its uncertainty is 0.

## Ranges

A function with the input `c` also takes a range.
It gives an array of the same shape.
`{NAMESPACE}.MEASURED` over a range gives one row for each cell.

## Errors

A bad input gives an Excel error. The message names the argument.

- `#VALUE!`: the input has the wrong type or is unknown. Example: `c: the text matches no constant`.
- `#NUM!`: a number is out of range. Example: `year: the year is not an adjustment that the library has`.

## Functions that Excel cannot call

{reasons}

## Functions

{chr(10).join(rows)}
## Release notes

### {VERSION}

- First release: {len(funcs)} functions in the namespace `{NAMESPACE}`.
- Based on the CODATA 2022 table, with the adjustments of 2010 and 2014.

{FOOTER}"""


LANGUAGE_LINE = "**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md)"
FOOTER = """---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
"""


def outputs():
    funcs = functions()
    return {
        "excel/functions.json": build_json(funcs),
        "excel/manifest.xml": build_manifest(funcs),
        "excel/src/registry.ts": build_registry(funcs),
        "excel/README.md": build_readme(funcs),
    }


def main() -> int:
    check = "--check" in sys.argv[1:]
    bad = 0
    for rel, text in outputs().items():
        path = ROOT / rel
        if check:
            if not path.exists() or path.read_text() != text:
                print(f"{rel} is not current: run python3 tools/gen_excel.py")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
