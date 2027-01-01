//! Runtime reference cases for the native Blood replay; no expected results are stored here.
use ricemath_constants::{
    Constant, Error, Measured, is_exact, key, measured, name, relative_uncertainty, uncertainty,
    unit, value,
};

fn pair(m: Measured<f64>) -> String {
    format!(
        "{:016x},{:016x}",
        m.value().to_bits(),
        m.std_dev().to_bits()
    )
}

fn main() {
    // Every constant includes all accessor examples and the Rust table-test edges.
    for (i, c) in Constant::ALL.into_iter().enumerate() {
        println!("value\t{i}\t{:016x}", value(c).to_bits());
        println!("uncertainty\t{i}\t{:016x}", uncertainty(c).to_bits());
        println!(
            "relative_uncertainty\t{i}\t{:016x}",
            relative_uncertainty(c).to_bits()
        );
        println!("unit\t{i}\t{}", unit(c));
        println!("is_exact\t{i}\t{}", is_exact(c));
        println!("measured\t{i}\t{}", pair(measured(c)));
        println!("name\t{i}\t{}", name(c));
        println!("key\t{i}\t{}", key(c));
    }
    // Inputs from codata_table and the native constructor edge tests.
    let inputs = [
        (1.0, -1.0),
        (1.0, f64::NAN),
        (1.0, f64::INFINITY),
        (1.0, f64::NEG_INFINITY),
        (f64::NAN, 0.0),
        (1.0, -0.0),
        (f64::NEG_INFINITY, 1.0),
        (1.5, 0.5),
        (2.0, 0.0),
    ];
    for (v, s) in inputs {
        let result = match Measured::new(v, s) {
            Ok(m) => pair(m),
            Err(_) => "BadStdDev".to_owned(),
        };
        println!(
            "Measured.new\t{:016x}\t{:016x}\t{result}",
            v.to_bits(),
            s.to_bits()
        );
    }
    for v in [2.0, f64::NAN, f64::NEG_INFINITY, -0.0] {
        let m = Measured::exact(v);
        println!("Measured.exact\t{:016x}\t{}", v.to_bits(), pair(m));
        println!("Measured.value\t{}\t{:016x}", pair(m), m.value().to_bits());
        println!(
            "Measured.std_dev\t{}\t{:016x}",
            pair(m),
            m.std_dev().to_bits()
        );
    }
    // Exercise field decoding as well as display of every plain error variant.
    for input in ["x", "mass", ""] {
        let finite = Error::NotFinite { input };
        println!("Error.NotFinite\t{input}\t{finite}");
        let range = Error::OutOfRange {
            input,
            rule: "positive",
        };
        println!("Error.OutOfRange\t{input}\tpositive\t{range}");
    }
    for input in ["", "mass", "x"] {
        let error = ricemath_constants::UncertainError::BadStdDev { input };
        println!("UncertainError.BadStdDev\t{input}\t{error}");
    }
}
