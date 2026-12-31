//! The examples of the task guides in docs/guide/. Each function is the code of one example; its
//! output must be the text block of the page. A wrong number on a page fails the test.

use core::fmt::Write;
use ricemath_constants::*;

fn page(file: &str) -> String {
    let path = format!("{}/docs/guide/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).expect("guide page")
}

fn block(page: &str, n: usize) -> String {
    let b = page.split("```text\n").nth(n + 1).expect("output block");
    b.split("```").next().expect("block end").to_string()
}

#[test]
fn value_page() {
    let p = page("get-the-value-of-a-constant.md");
    let mut o = String::new();
    let m = value(Constant::ElectronMass);
    writeln!(o, "{m:e} {}", unit(Constant::ElectronMass)).unwrap();
    assert_eq!(o, block(&p, 0));
}

#[test]
fn find_page() {
    let p = page("find-a-constant-by-name.md");
    let mut o = String::new();
    let c = find("c").unwrap();
    writeln!(o, "{} / {}", key(c), name(c)).unwrap();
    let mut out = [Constant::SpeedOfLight; 32];
    let n = search("neutron mass", &mut out);
    writeln!(o, "{}", out[..n].contains(&Constant::NeutronMass)).unwrap();
    if let Err(e) = find("nothing here") {
        writeln!(o, "{e}").unwrap();
    }
    assert_eq!(o, block(&p, 0));
    assert!(find("fine_structure").is_err());
}

#[test]
fn uncertainty_page() {
    let p = page("get-the-uncertainty-of-a-constant.md");
    let mut o = String::new();
    let c = Constant::ProtonMass;
    writeln!(o, "{:e}", uncertainty(c)).unwrap();
    writeln!(o, "{:e}", relative_uncertainty(c)).unwrap();
    let m = measured(c);
    writeln!(o, "{:e} +/- {:e}", m.value(), m.std_dev()).unwrap();
    assert_eq!(o, block(&p, 0));
}

#[test]
fn exact_page() {
    let p = page("check-if-a-constant-is-exact.md");
    let mut o = String::new();
    writeln!(o, "{}", is_exact(Constant::Planck)).unwrap();
    writeln!(o, "{}", is_exact(Constant::ProtonMass)).unwrap();
    writeln!(o, "{:?}", is_exact_in(Constant::Planck, 2014)).unwrap();
    assert_eq!(o, block(&p, 0));
}

#[test]
fn adjustments_page() {
    let p = page("compare-a-constant-across-adjustments.md");
    let mut o = String::new();
    writeln!(o, "{:?}", years()).unwrap();
    writeln!(o, "{:?}", value_in(Constant::Planck, 2014)).unwrap();
    writeln!(o, "{:?}", value_in(Constant::Planck, 2022)).unwrap();
    let g = change_in_sigma(Constant::NewtonianGravitation, 2014, 2022);
    writeln!(o, "{g:?}").unwrap();
    assert_eq!(o, block(&p, 0));
    let mut e = String::new();
    writeln!(e, "{}", value_in(Constant::Planck, 2018).unwrap_err()).unwrap();
    let f = change_in_sigma(Constant::Planck, 2022, 2014).unwrap_err();
    writeln!(e, "{f}").unwrap();
    assert_eq!(e, block(&p, 1));
}

#[test]
fn index_links_every_guide() {
    let idx = page("index.md");
    let mut guides = 0;
    for l in idx.split("](").skip(1) {
        let f = l.split(')').next().unwrap();
        if f.contains(".md") && f != "numbers-with-an-uncertainty.md" {
            let p = page(f);
            assert!(p.contains("```rust") && p.contains("```python"));
            assert!(p.contains("| Name |"));
            guides += 1;
        }
    }
    assert!(guides >= 4);
    assert!(idx.contains("## Which function do I need?"));
    assert!(idx.contains("numbers-with-an-uncertainty.md"));
}
