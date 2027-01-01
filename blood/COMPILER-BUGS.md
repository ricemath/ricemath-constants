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
