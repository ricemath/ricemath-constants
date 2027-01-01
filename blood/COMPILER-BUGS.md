# Blood compiler fault records

This document records compiler faults found by this port for Blood developers.
Each suspected fault has a separate section with a complete offline reproducer.

A fault section contains:

- Smallest complete reproducer and its `package.blood`.
- Exact commands and output of `blood --version`.
- Operating system and version, and processor architecture.
- Expected output and actual output with full messages.
- Workaround and useful notes, including attempts and sizes.

No suspected compiler faults have been found yet.

## Language limits, not compiler faults

These examples are deliberately rejected by 0.0.25. They are documentation only,
not source files in the workspace. No library function needed an omission.

An unrestricted alias is not supported; expand the tuple type at its use:

```blood
namespace limits
priv type Row = (str, f64, f64)
```

Text is not `Copy`; retain the payload fields and omit that derive:

```blood
namespace limits
@derive(Copy)
struct Message { input: str }
```

Six-element tuples have no standard `Eq` implementation; compare fields:

```blood
namespace limits
test "six fields" {
    let a: (u64, u64, u64, u64, u64, u64) = (0, 0, 0, 0, 0, 0)
    assert a == a
}
```

Mixed float lists need an explicit element type, for example
`let values: [f64; 2] = [-1.0, std.f64.NAN]`.

### Entry result type

A program entry returns `()` or `u8`; `i32` is rejected at native build time:

```blood
namespace limits
pub fn main() -> i32 { 1 }
```

Use `pub fn main() -> u8 { 1 }` to report an unsuccessful comparison without an
uncaught failure after the final diagnostic. This is a language limit, not a
compiler fault; no ported function is blocked.

### Array membership

Fixed arrays have no `.contains` method in 0.0.25. This is a library enhancement,
not a compiler fault. A small complete program is:

```blood
namespace limits
pub fn main() {
    let names: [str; 1] = ["years"]
    let found = names.contains("years")
    assert found
}
```

With `package.blood` containing `Package { name: "limits", version: "0.1.0", caps: [] }`,
`blood check` rejects the call with `no method .contains on [str; 1]`.
The replay uses an explicit loop to compare each array element instead.
