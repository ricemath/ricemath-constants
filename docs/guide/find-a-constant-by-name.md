# Find a constant by name, symbol or key

Call `find(text)` for one constant. Call `search(text, &mut out)` for all constants whose key, name or alias contains the text. Case does not matter.

## Example

```rust
use ricemath_constants::{find, key, name, search, Constant};

let c = find("c").unwrap();
println!("{} / {}", key(c), name(c));
let mut out = [Constant::SpeedOfLight; 32];
let n = search("neutron mass", &mut out);
println!("{}", out[..n].contains(&Constant::NeutronMass));
match find("nothing here") {
    Ok(_) => {}
    Err(e) => println!("{e}"),
}
```

```text
speed_of_light / speed of light in vacuum
true
`text` has no constant: "nothing here"
```

## The same calls in Python

```python
import pyrmathconstants as rm

i = rm.find("c")  # an index
print(rm.key(i))  # speed_of_light
hits = rm.search("neutron mass")  # a list of indexes
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `text` | none | any text | `find` gives an error; `search` writes nothing. |
| `out` | none | any slice, also an empty one | `search` stops when the slice is full. |

An empty text matches every constant in `search`.

## Errors

`find` returns `LookupError`. `NotFound` names your text: check the spelling or use `search`. `Ambiguous` names two keys: pick one and call `find` with that key. `search` has no error and never panics.

## Pitfalls

- `find` needs the whole key, symbol or name. `find("fine_structure")` fails because the key is `fine_structure_constant`. Use `search("fine structure", &mut out)` when you do not know it.
- Give `search` a large enough slice. The call returns the number written, not the number of matches.
- A short text, such as `mu`, may match no constant in `find`.

## Related

[`find`, `search`, `from_key` and `list`](../pages/functions.md), [get the value of a constant](get-the-value-of-a-constant.md).
