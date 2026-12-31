step "C#: NuGet package with the native library, isolated package replay"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-constants-capi
bash csharp/pack.sh
