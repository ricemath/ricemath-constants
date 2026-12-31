//! Replays the fixtures of tests/data/ through the exported worksheet functions (with real XLOPER12 values)
//! and compares with the Rust crate. Also checks the coverage of the C header, the errors and the registration.

type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;

fn column(row: &[String], i: usize) -> TestResult<&str> {
    row.get(i)
        .map(String::as_str)
        .ok_or_else(|| "missing fixture column".into())
}

use ricemath_constants as rm;
use ricemath_constants_xll::core::{Arg, ErrorKind, FUNCTIONS, Failure, Out};
use ricemath_constants_xll::xl::{
    EXPORTS, Export, XLBIT_DLL_FREE, XLERR_NUM, XLERR_VALUE, XLTYPE_BOOL, XLTYPE_ERR, XLTYPE_NUM,
    XLTYPE_STR, XlValue, Xloper12, read_arg, register_call, xlAutoFree12,
};

/// What Excel reads back from a call.
#[derive(Debug, PartialEq)]
enum Reply {
    Out(Out),
    Err(i32),
}

/// An argument as an XLOPER12 that the test keeps alive.
struct Holder {
    x: Xloper12,
    _units: Option<Vec<u16>>,
}

fn holder(a: &Arg) -> TestResult<Holder> {
    Ok(match a {
        Arg::Num(n) => Holder {
            x: Xloper12 {
                val: XlValue { num: *n },
                xltype: XLTYPE_NUM,
            },
            _units: None,
        },
        Arg::Bool(b) => Holder {
            x: Xloper12 {
                val: XlValue { w: i32::from(*b) },
                xltype: XLTYPE_BOOL,
            },
            _units: None,
        },
        Arg::Text(t) => {
            let mut u: Vec<u16> = vec![0];
            u.extend(t.encode_utf16());
            let length = u16::try_from(u.len() - 1)?;
            *u.first_mut().ok_or("missing string length")? = length;
            let p = u.as_mut_ptr();
            Holder {
                x: Xloper12 {
                    val: XlValue { str_: p },
                    xltype: XLTYPE_STR,
                },
                _units: Some(u),
            }
        }
        Arg::Missing => Holder {
            x: Xloper12::empty(0x0080),
            _units: None,
        },
        Arg::Other => Holder {
            x: Xloper12::empty(0x0040),
            _units: None,
        },
    })
}

fn symbol_of(name: &str) -> TestResult<&'static str> {
    Ok(FUNCTIONS
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("no function {name}"))?
        .symbol)
}

/// Calls the exported function of a worksheet name, reads the result and gives it back to `xlAutoFree12`.
fn call(name: &str, args: &[Arg]) -> TestResult<Reply> {
    let symbol = symbol_of(name)?;
    let h: Vec<Holder> = args.iter().map(holder).collect::<TestResult<_>>()?;
    let p: Vec<*const Xloper12> = h.iter().map(|x| &raw const x.x).collect();
    let export = EXPORTS
        .iter()
        .find(|e| e.0 == symbol)
        .ok_or_else(|| format!("no export {symbol}"))?
        .1;
    let r = match (export, p.as_slice()) {
        (Export::A0(f), []) => f(),
        (Export::A1(f), [a]) => f(*a),
        (Export::A2(f), [a, b]) => f(*a, *b),
        (Export::A3(f), [a, b, c]) => f(*a, *b, *c),
        _ => return Err(format!("{name}: wrong number of arguments").into()),
    };
    assert!(!r.is_null());
    // SAFETY: `r` is a result of an export; it stays valid until `xlAutoFree12`.
    let x = unsafe { *r };
    assert!(
        x.xltype & XLBIT_DLL_FREE != 0,
        "{name}: the result must ask for xlAutoFree12"
    );
    let out = match x.xltype & 0x0FFF {
        // SAFETY: the matched type tag identifies the error union field.
        XLTYPE_ERR => Reply::Err(unsafe { x.val.err }),
        // SAFETY: the matched type tag identifies the numeric union field.
        XLTYPE_NUM => Reply::Out(Out::Num(unsafe { x.val.num })),
        // SAFETY: the matched type tag identifies the logical union field.
        XLTYPE_BOOL => Reply::Out(Out::Bool(unsafe { x.val.w } != 0)),
        _ => match read_arg(r) {
            Arg::Text(t) => Reply::Out(Out::Text(t)),
            other => {
                xlAutoFree12(r);
                return Err(format!("{name}: unexpected result {other:?}").into());
            }
        },
    };
    xlAutoFree12(r);
    Ok(out)
}

fn num(name: &str, args: &[Arg]) -> TestResult<f64> {
    match call(name, args)? {
        Reply::Out(Out::Num(x)) => Ok(x),
        other => Err(format!("{name}: {other:?}").into()),
    }
}

fn text(name: &str, args: &[Arg]) -> TestResult<String> {
    match call(name, args)? {
        Reply::Out(Out::Text(x)) => Ok(x),
        other => Err(format!("{name}: {other:?}").into()),
    }
}

fn f(name: &str) -> String {
    format!("RM.CONSTANTS.{name}")
}

fn data(name: &str) -> TestResult<Vec<Vec<String>>> {
    let path = format!("{}/../tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
    Ok(std::fs::read_to_string(path)?
        .lines()
        .skip(1)
        .filter(|l| !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

fn idx(i: usize) -> TestResult<Arg> {
    Ok(Arg::Num(f64::from(u32::try_from(i)?)))
}

#[test]
fn every_constant_equals_the_rust_result_bit_for_bit() -> TestResult {
    for (i, c) in rm::list().enumerate() {
        let m = rm::measured(c);
        assert_eq!(
            num(&f("VALUE"), &[idx(i)?])?.to_bits(),
            m.value().to_bits(),
            "value {i}"
        );
        assert_eq!(
            num(&f("UNCERTAINTY"), &[idx(i)?])?.to_bits(),
            m.std_dev().to_bits(),
            "u {i}"
        );
        assert_eq!(
            num(&f("RELATIVE_UNCERTAINTY"), &[idx(i)?])?.to_bits(),
            rm::relative_uncertainty(c).to_bits()
        );
        assert_eq!(
            call(&f("IS_EXACT"), &[idx(i)?])?,
            Reply::Out(Out::Bool(rm::is_exact(c)))
        );
        assert_eq!(text(&f("UNIT"), &[idx(i)?])?, rm::unit(c));
        assert_eq!(text(&f("NAME"), &[idx(i)?])?, rm::name(c));
        assert_eq!(text(&f("KEY"), &[idx(i)?])?, rm::key(c));
        // The text form of the argument gives the same constant.
        let key = Arg::Text(rm::key(c).to_string());
        assert_eq!(
            num(&f("VALUE"), core::slice::from_ref(&key))?.to_bits(),
            m.value().to_bits()
        );
        assert_eq!(
            num(&f("FROM_KEY"), &[Arg::Text(rm::key(c).to_string())])?,
            f64::from(u32::try_from(i)?)
        );
        for y in rm::years() {
            let want = rm::value_in(c, *y);
            match want {
                Ok(v) => {
                    assert_eq!(
                        num(&f("VALUE_IN"), &[idx(i)?, Arg::Num(f64::from(*y))])?.to_bits(),
                        v.to_bits()
                    );
                    assert_eq!(
                        call(&f("IS_EXACT_IN"), &[idx(i)?, Arg::Num(f64::from(*y))])?,
                        Reply::Out(Out::Bool(rm::is_exact_in(c, *y)?))
                    );
                }
                Err(_) => assert_eq!(
                    call(&f("VALUE_IN"), &[idx(i)?, Arg::Num(f64::from(*y))])?,
                    Reply::Err(XLERR_NUM)
                ),
            }
            for z in rm::years() {
                let a = [idx(i)?, Arg::Num(f64::from(*y)), Arg::Num(f64::from(*z))];
                match rm::change_in_sigma(c, *y, *z) {
                    Ok(v) => assert_eq!(num(&f("CHANGE_IN_SIGMA"), &a)?.to_bits(), v.to_bits()),
                    Err(_) => assert!(matches!(call(&f("CHANGE_IN_SIGMA"), &a)?, Reply::Err(_))),
                }
            }
        }
    }
    assert_eq!(num(&f("CODATA_YEAR"), &[])?, f64::from(rm::codata_year()));
    Ok(())
}

#[test]
fn named_fixtures_replay_through_the_registered_functions() -> TestResult {
    for r in data("named_constants.tsv")? {
        let (function, key, expected, sd) = (
            column(&r, 0)?,
            column(&r, 1)?,
            column(&r, 2)?.parse::<f64>()?,
            column(&r, 3)?.parse::<f64>()?,
        );
        let got = num(&f(&function.to_uppercase()), &[])?;
        assert!(
            (got - expected).abs() <= 1e-15 * expected.abs(),
            "{function}: {got} {expected}"
        );
        let by_key = num(&f("VALUE"), &[Arg::Text(key.to_string())])?;
        assert_eq!(by_key.to_bits(), got.to_bits(), "{function} by key {key}");
        let u = num(&f("UNCERTAINTY"), &[Arg::Text(key.to_string())])?;
        assert!(
            (u - sd).abs() <= 1e-15 * sd.abs().max(1e-300),
            "{function} uncertainty {u} {sd}"
        );
    }
    Ok(())
}

#[test]
fn earlier_year_fixtures_replay_with_the_tolerance_of_the_other_bindings() -> TestResult {
    let rows = data("earlier_years.tsv")?;
    assert!(rows.len() > 900);
    for r in rows {
        let (kind, key, y, from) = (
            column(&r, 0)?,
            column(&r, 1)?,
            column(&r, 2)?.parse::<f64>()?,
            column(&r, 3)?.parse::<f64>()?,
        );
        let want = column(&r, 4)?.parse::<f64>()?;
        let k = Arg::Text(key.to_string());
        if kind == "value" {
            let got = num(&f("VALUE_IN"), &[k, Arg::Num(y)])?;
            assert!(
                (got - want).abs() <= 1e-15 * want.abs(),
                "{key} {y}: {got} {want}"
            );
        } else {
            let got = num(&f("CHANGE_IN_SIGMA"), &[k, Arg::Num(from), Arg::Num(y)])?;
            let c = rm::find(key).map_err(|e| e.to_string())?;
            let from_year: u16 = column(&r, 3)?.parse()?;
            let m = rm::measured_in(c, from_year)?;
            let tolerance = 3e-16 * m.value().abs() / m.std_dev() + 1e-12 * want.abs();
            assert!(
                (got - want).abs() <= tolerance,
                "{key} {from} {y}: {got} {want}"
            );
        }
    }
    Ok(())
}

#[test]
fn rejected_input_gives_the_kind_and_the_argument() -> TestResult {
    let cases: Vec<(&str, Vec<Arg>, ErrorKind, &str)> = vec![
        ("VALUE", vec![Arg::Num(100_000.0)], ErrorKind::Num, "c"),
        ("VALUE", vec![Arg::Num(-1.0)], ErrorKind::Num, "c"),
        ("VALUE", vec![Arg::Num(1.5)], ErrorKind::Num, "c"),
        ("VALUE", vec![Arg::Num(f64::NAN)], ErrorKind::Num, "c"),
        (
            "VALUE",
            vec![Arg::Text("no such constant".into())],
            ErrorKind::Value,
            "c",
        ),
        ("VALUE", vec![Arg::Bool(true)], ErrorKind::Value, "c"),
        ("VALUE", vec![Arg::Missing], ErrorKind::Value, "c"),
        ("VALUE", vec![Arg::Other], ErrorKind::Value, "c"),
        (
            "NAME",
            vec![Arg::Text("x".repeat(300))],
            ErrorKind::Value,
            "c",
        ),
        (
            "VALUE_IN",
            vec![Arg::Num(0.0), Arg::Num(2018.0)],
            ErrorKind::Num,
            "year",
        ),
        (
            "VALUE_IN",
            vec![Arg::Num(0.0), Arg::Num(70_000.0)],
            ErrorKind::Num,
            "year",
        ),
        (
            "VALUE_IN",
            vec![Arg::Num(0.0), Arg::Text("2014".into())],
            ErrorKind::Value,
            "year",
        ),
        (
            "CHANGE_IN_SIGMA",
            vec![
                Arg::Text("planck".into()),
                Arg::Num(2022.0),
                Arg::Num(2014.0),
            ],
            ErrorKind::Num,
            "from_year",
        ),
        (
            "CHANGE_IN_SIGMA",
            vec![
                Arg::Text("planck".into()),
                Arg::Num(2014.0),
                Arg::Num(2018.0),
            ],
            ErrorKind::Num,
            "to_year",
        ),
        (
            "FIND",
            vec![Arg::Text("no such constant".into())],
            ErrorKind::Value,
            "text",
        ),
        (
            "FROM_KEY",
            vec![Arg::Text("Planck".into())],
            ErrorKind::Value,
            "text",
        ),
        ("FROM_KEY", vec![Arg::Num(3.0)], ErrorKind::Value, "text"),
    ];
    for (name, args, kind, argument) in cases {
        let spec = FUNCTIONS
            .iter()
            .find(|s| s.name == f(name))
            .ok_or("missing function")?;
        let err: Failure = (spec.run)(&args).expect_err(name);
        assert_eq!(
            (err.kind, err.argument.as_str()),
            (kind, argument),
            "{name} {args:?}"
        );
        assert!(!err.reason.is_empty(), "{name}: no reason");
        let code = if kind == ErrorKind::Num {
            XLERR_NUM
        } else {
            XLERR_VALUE
        };
        assert_eq!(call(&f(name), &args)?, Reply::Err(code), "{name} {args:?}");
    }
    Ok(())
}

#[test]
fn the_functions_still_work_after_errors() -> TestResult {
    for n in 0..2000 {
        let _ = call(&f("FIND"), &[Arg::Text("nope".into())])?;
        let _ = call(&f("NAME"), &[Arg::Num(f64::from(n % 300))])?;
    }
    assert_eq!(
        num(&f("VALUE"), &[Arg::Text("speed_of_light".into())])?,
        299_792_458.0
    );
    Ok(())
}

#[test]
fn exports_and_functions_agree() -> TestResult {
    // The exports and the table agree: each export has a function and each function an export.
    for s in FUNCTIONS {
        assert!(
            EXPORTS.iter().any(|e| e.0 == s.symbol),
            "no export {}",
            s.symbol
        );
    }
    assert_eq!(EXPORTS.len(), FUNCTIONS.len());
    Ok(())
}

#[test]
fn registration_data_is_complete_and_inside_the_excel_limits() -> TestResult {
    let mut names = std::collections::HashSet::new();
    for s in FUNCTIONS {
        let r = register_call(s);
        assert!(names.insert(s.name), "duplicate {}", s.name);
        assert!(s.name.starts_with("RM.CONSTANTS."));
        assert_eq!(r.type_text.len(), s.args.len() + 1);
        assert!(r.type_text.bytes().all(|b| b == b'Q'));
        assert!(!r.help.is_empty() && r.help.len() <= 255, "{} help", s.name);
        assert!(r.argument_text.len() <= 255);
        assert_eq!(r.arg_help.len(), s.args.len());
        assert!(
            r.arg_help.iter().all(|h| !h.is_empty() && h.len() <= 255),
            "{} argument help",
            s.name
        );
        assert!(s.args.len() <= 3);
    }
    assert!(FUNCTIONS.len() <= 50);
    Ok(())
}

#[test]
fn the_xloper_has_the_size_of_the_excel_structure() -> TestResult {
    #[cfg(target_pointer_width = "64")]
    assert_eq!(size_of::<Xloper12>(), 24);
    Ok(())
}

#[test]
fn each_c_function_has_a_worksheet_function_or_a_reason_on_the_page() -> TestResult {
    let header = std::fs::read_to_string(format!(
        "{}/../capi/include/ricemath_constants.h",
        env!("CARGO_MANIFEST_DIR")
    ))?;
    let page = std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR")))?;
    let mut seen = 0;
    for line in header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_constants_"))
    {
        let c_name = line
            .strip_prefix("int32_t ")
            .ok_or("missing C return type")?
            .split('(')
            .next()
            .ok_or("missing C name")?;
        seen += 1;
        if FUNCTIONS.iter().any(|s| s.c_function == c_name) {
            continue;
        }
        // Not registered: the page names the C function and says why.
        let short = c_name.trim_start_matches("rm_constants_");
        let named_u = short.strip_suffix("_u").is_some_and(|b| {
            FUNCTIONS
                .iter()
                .any(|s| s.c_function == format!("rm_constants_{b}"))
        });
        let key = if named_u { "_U" } else { short };
        assert!(
            page.contains(&format!("`{key}`")) || page.contains(&format!("`{key}_u`")),
            "page does not name {c_name}"
        );
    }
    assert!(seen > 40);
    for line in page
        .lines()
        .filter(|l| l.starts_with("- `") && l.contains("not in Excel"))
    {
        assert!(line.contains("because"), "no reason: {line}");
    }
    for s in FUNCTIONS {
        assert!(page.contains(s.name), "page does not describe {}", s.name);
    }
    Ok(())
}
