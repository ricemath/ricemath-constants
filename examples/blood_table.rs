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

fn outcome<T>(result: Result<T, Error>, encode: impl FnOnce(T) -> String) -> String {
    match result {
        Ok(value) => encode(value),
        Err(error) => format!("OutOfRange:{error}"),
    }
}

fn years_table(out: &mut impl std::io::Write) -> std::io::Result<()> {
    // Three independent calls of the argument-free function; the field is a repetition id.
    for repeat in 0..3 {
        let list = ricemath_constants::years()
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",");
        writeln!(out, "years\t{repeat}\t{list}")?;
    }
    // All constants, supported adjustments, unsupported Rust edge years, and all year pairs.
    for (i, c) in Constant::ALL.into_iter().enumerate() {
        for year in [2010, 2014, 2022, 0, 2009, 2018, 2019, u16::MAX] {
            writeln!(
                out,
                "value_in\t{i}\t{year}\t{}",
                outcome(ricemath_constants::value_in(c, year), |v| format!(
                    "{:016x}",
                    v.to_bits()
                ))
            )?;
            writeln!(
                out,
                "value_in_f32\t{i}\t{year}\t{}",
                outcome(ricemath_constants::value_in_f32(c, year), |v| format!(
                    "{:08x}",
                    v.to_bits()
                ))
            )?;
            writeln!(
                out,
                "measured_in\t{i}\t{year}\t{}",
                outcome(ricemath_constants::measured_in(c, year), pair)
            )?;
            writeln!(
                out,
                "measured_in_f32\t{i}\t{year}\t{}",
                outcome(ricemath_constants::measured_in_f32(c, year), pair)
            )?;
            writeln!(
                out,
                "is_exact_in\t{i}\t{year}\t{}",
                outcome(ricemath_constants::is_exact_in(c, year), |v| v.to_string())
            )?;
            for to in [2010, 2014, 2022, 0, 2009, 2018, 2019, u16::MAX] {
                writeln!(
                    out,
                    "change_in_sigma\t{i}\t{year}\t{to}\t{}",
                    outcome(
                        ricemath_constants::change_in_sigma(c, year, to),
                        |v| format!("{:016x}", v.to_bits())
                    )
                )?;
                writeln!(
                    out,
                    "change_in_sigma_f32\t{i}\t{year}\t{to}\t{}",
                    outcome(
                        ricemath_constants::change_in_sigma_f32(c, year, to),
                        |v| format!("{:08x}", v.to_bits())
                    )
                )?;
            }
        }
    }
    Ok(())
}

fn lookup_outcome(result: Result<Constant, ricemath_constants::LookupError<'_>>) -> String {
    match result {
        Ok(c) => key(c).to_owned(),
        Err(ricemath_constants::LookupError::NotFound { text }) => format!("NotFound:{text}"),
        Err(ricemath_constants::LookupError::Ambiguous {
            text,
            first,
            second,
        }) => {
            format!("Ambiguous:{text}:{first}:{second}")
        }
        Err(error) => format!("Unknown:{error}"),
    }
}

fn lookup_find_table(out: &mut impl std::io::Write) -> std::io::Result<()> {
    let mut queries = std::collections::BTreeSet::new();
    for text in [
        "speed_of_light",
        "SPEED_OF_LIGHT",
        "c",
        "h",
        "hbar",
        "e",
        "k_B",
        "K_B",
        "N_A",
        "R",
        "G",
        "Speed Of Light In Vacuum",
        "",
        "no such constant",
        "c c",
        "\0",
        "é",
        "nothing",
        "zzz",
        "planck_constant",
        "gas_constant",
    ] {
        queries.insert(text);
    }
    for text in [
        "c",
        "h",
        "hbar",
        "e",
        "k_B",
        "k",
        "N_A",
        "R",
        "G",
        "m_e",
        "m_p",
        "m_n",
        "m_u",
        "alpha",
        "eps_0",
        "sigma",
        "R_inf",
        "a_0",
        "mu_B",
        "F",
        "planck_constant",
        "gas_constant",
        "gravitational_constant",
        "faraday",
        "mu0",
    ] {
        queries.insert(text);
    }
    // Every alias and every constant key/name are exercised independently of the port.
    for c in Constant::ALL {
        queries.insert(key(c));
        queries.insert(name(c));
    }
    for text in queries {
        writeln!(
            out,
            "find\t{text}\t{}",
            lookup_outcome(ricemath_constants::find(text))
        )?;
    }
    Ok(())
}

fn lookup_table(out: &mut impl std::io::Write) -> std::io::Result<()> {
    lookup_find_table(out)?;
    for text in [
        "planck",
        "Planck",
        "",
        "nothing",
        "speed_of_light",
        "é",
        "\0",
    ] {
        writeln!(
            out,
            "from_key\t{text}\t{}",
            lookup_outcome(ricemath_constants::from_key(text))
        )?;
    }
    for text in [
        "",
        "NEUTRON MASS",
        "neutron mass",
        "zzzz",
        "mass",
        "k_b",
        "é",
        "\0",
    ] {
        for capacity in [0, 1, 3, 32, 300] {
            let mut buffer = vec![Constant::SpeedOfLight; capacity];
            let n = ricemath_constants::search(text, &mut buffer);
            let result = buffer
                .iter()
                .take(n)
                .map(|c| key(*c))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(out, "search\t{text}\t{capacity}\t{result}")?;
        }
    }
    for repeat in 0..3 {
        let result = ricemath_constants::list()
            .map(key)
            .collect::<Vec<_>>()
            .join(",");
        writeln!(out, "list\t{repeat}\t{result}")?;
        writeln!(
            out,
            "codata_year\t{repeat}\t{}",
            ricemath_constants::codata_year()
        )?;
    }
    Ok(())
}

fn named_table(out: &mut impl std::io::Write) -> std::io::Result<()> {
    // Three calls cover the unit, documentation and no-argument edge use cases.
    for repeat in 0..3 {
        writeln!(
            out,
            "speed_of_light\t{repeat}\t{:016x}",
            ricemath_constants::speed_of_light().to_bits()
        )?;
        writeln!(
            out,
            "speed_of_light_u\t{repeat}\t{}",
            pair(ricemath_constants::speed_of_light_u())
        )?;
        writeln!(
            out,
            "speed_of_light_f32\t{repeat}\t{:08x}",
            ricemath_constants::speed_of_light_f32().to_bits()
        )?;
        writeln!(
            out,
            "planck\t{repeat}\t{:016x}",
            ricemath_constants::planck().to_bits()
        )?;
        writeln!(
            out,
            "planck_u\t{repeat}\t{}",
            pair(ricemath_constants::planck_u())
        )?;
        writeln!(
            out,
            "planck_f32\t{repeat}\t{:08x}",
            ricemath_constants::planck_f32().to_bits()
        )?;
        writeln!(
            out,
            "reduced_planck\t{repeat}\t{:016x}",
            ricemath_constants::reduced_planck().to_bits()
        )?;
        writeln!(
            out,
            "reduced_planck_u\t{repeat}\t{}",
            pair(ricemath_constants::reduced_planck_u())
        )?;
        writeln!(
            out,
            "reduced_planck_f32\t{repeat}\t{:08x}",
            ricemath_constants::reduced_planck_f32().to_bits()
        )?;
        writeln!(
            out,
            "elementary_charge\t{repeat}\t{:016x}",
            ricemath_constants::elementary_charge().to_bits()
        )?;
        writeln!(
            out,
            "elementary_charge_u\t{repeat}\t{}",
            pair(ricemath_constants::elementary_charge_u())
        )?;
        writeln!(
            out,
            "elementary_charge_f32\t{repeat}\t{:08x}",
            ricemath_constants::elementary_charge_f32().to_bits()
        )?;
        writeln!(
            out,
            "boltzmann\t{repeat}\t{:016x}",
            ricemath_constants::boltzmann().to_bits()
        )?;
        writeln!(
            out,
            "boltzmann_u\t{repeat}\t{}",
            pair(ricemath_constants::boltzmann_u())
        )?;
        writeln!(
            out,
            "boltzmann_f32\t{repeat}\t{:08x}",
            ricemath_constants::boltzmann_f32().to_bits()
        )?;
        writeln!(
            out,
            "avogadro\t{repeat}\t{:016x}",
            ricemath_constants::avogadro().to_bits()
        )?;
        writeln!(
            out,
            "avogadro_u\t{repeat}\t{}",
            pair(ricemath_constants::avogadro_u())
        )?;
        writeln!(
            out,
            "avogadro_f32\t{repeat}\t{:08x}",
            ricemath_constants::avogadro_f32().to_bits()
        )?;
        writeln!(
            out,
            "gas_constant\t{repeat}\t{:016x}",
            ricemath_constants::gas_constant().to_bits()
        )?;
        writeln!(
            out,
            "gas_constant_u\t{repeat}\t{}",
            pair(ricemath_constants::gas_constant_u())
        )?;
        writeln!(
            out,
            "gas_constant_f32\t{repeat}\t{:08x}",
            ricemath_constants::gas_constant_f32().to_bits()
        )?;
        writeln!(
            out,
            "gravitation\t{repeat}\t{:016x}",
            ricemath_constants::gravitation().to_bits()
        )?;
        writeln!(
            out,
            "gravitation_u\t{repeat}\t{}",
            pair(ricemath_constants::gravitation_u())
        )?;
        writeln!(
            out,
            "gravitation_f32\t{repeat}\t{:08x}",
            ricemath_constants::gravitation_f32().to_bits()
        )?;
        writeln!(
            out,
            "electron_mass\t{repeat}\t{:016x}",
            ricemath_constants::electron_mass().to_bits()
        )?;
        writeln!(
            out,
            "electron_mass_u\t{repeat}\t{}",
            pair(ricemath_constants::electron_mass_u())
        )?;
        writeln!(
            out,
            "electron_mass_f32\t{repeat}\t{:08x}",
            ricemath_constants::electron_mass_f32().to_bits()
        )?;
        writeln!(
            out,
            "proton_mass\t{repeat}\t{:016x}",
            ricemath_constants::proton_mass().to_bits()
        )?;
        writeln!(
            out,
            "proton_mass_u\t{repeat}\t{}",
            pair(ricemath_constants::proton_mass_u())
        )?;
        writeln!(
            out,
            "proton_mass_f32\t{repeat}\t{:08x}",
            ricemath_constants::proton_mass_f32().to_bits()
        )?;
    }
    Ok(())
}

fn table(out: &mut impl std::io::Write) -> std::io::Result<()> {
    // Every constant includes all accessor examples and the Rust table-test edges.
    for (i, c) in Constant::ALL.into_iter().enumerate() {
        writeln!(out, "value\t{i}\t{:016x}", value(c).to_bits())?;
        writeln!(out, "uncertainty\t{i}\t{:016x}", uncertainty(c).to_bits())?;
        writeln!(
            out,
            "relative_uncertainty\t{i}\t{:016x}",
            relative_uncertainty(c).to_bits()
        )?;
        writeln!(out, "unit\t{i}\t{}", unit(c))?;
        writeln!(out, "is_exact\t{i}\t{}", is_exact(c))?;
        writeln!(out, "measured\t{i}\t{}", pair(measured(c)))?;
        writeln!(out, "name\t{i}\t{}", name(c))?;
        writeln!(out, "key\t{i}\t{}", key(c))?;
    }
    years_table(out)?;
    lookup_table(out)?;
    named_table(out)?;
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
        writeln!(
            out,
            "Measured.new\t{:016x}\t{:016x}\t{result}",
            v.to_bits(),
            s.to_bits()
        )?;
    }
    for v in [2.0, f64::NAN, f64::NEG_INFINITY, -0.0] {
        let m = Measured::exact(v);
        writeln!(out, "Measured.exact\t{:016x}\t{}", v.to_bits(), pair(m))?;
        writeln!(
            out,
            "Measured.value\t{}\t{:016x}",
            pair(m),
            m.value().to_bits()
        )?;
        writeln!(
            out,
            "Measured.std_dev\t{}\t{:016x}",
            pair(m),
            m.std_dev().to_bits()
        )?;
    }
    // Exercise field decoding as well as display of every plain error variant.
    for input in ["x", "mass", ""] {
        let finite = Error::NotFinite { input };
        writeln!(out, "Error.NotFinite\t{input}\t{finite}")?;
        let range = Error::OutOfRange {
            input,
            rule: "positive",
        };
        writeln!(out, "Error.OutOfRange\t{input}\tpositive\t{range}")?;
    }
    for input in ["", "mass", "x"] {
        let error = ricemath_constants::UncertainError::BadStdDev { input };
        writeln!(out, "UncertainError.BadStdDev\t{input}\t{error}")?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    table(&mut std::io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::table;
    use std::collections::{BTreeMap, BTreeSet};

    fn generated() -> Result<String, Box<dyn core::error::Error>> {
        let mut buffer = Vec::new();
        table(&mut buffer)?;
        Ok(String::from_utf8(buffer)?)
    }

    #[test]
    fn rust_table_encoding() -> Result<(), Box<dyn core::error::Error>> {
        for row in generated()?.lines() {
            let fields: Vec<_> = row.split('\t').collect();
            let function = fields.first().ok_or("missing function")?;
            let result = fields.last().ok_or("missing result")?;
            assert!(fields.len() >= 3);
            if ["value", "uncertainty", "relative_uncertainty"].contains(function) {
                assert_eq!(result.len(), 16);
                u64::from_str_radix(result, 16)?;
            }
            if *function == "measured" || *function == "Measured.exact" {
                let values: Vec<_> = result.split(',').collect();
                assert_eq!(values.len(), 2);
                for bits in values {
                    assert_eq!(bits.len(), 16);
                    u64::from_str_radix(bits, 16)?;
                }
            }
            if function.starts_with("Measured.") {
                for argument in fields.iter().skip(1).take(fields.len() - 2) {
                    for bits in argument.split(',') {
                        assert_eq!(bits.len(), 16);
                        u64::from_str_radix(bits, 16)?;
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn first_named_group_coverage() -> Result<(), Box<dyn core::error::Error>> {
        let text = generated()?;
        // Given declarations 1–20, every plain, measured and generated form has three calls.
        for name in [
            "speed_of_light",
            "planck",
            "reduced_planck",
            "elementary_charge",
            "boltzmann",
            "avogadro",
            "gas_constant",
            "gravitation",
            "electron_mass",
            "proton_mass",
        ] {
            for suffix in ["", "_u", "_f32"] {
                let function = format!("{name}{suffix}");
                let rows: Vec<_> = text
                    .lines()
                    .filter(|row| row.starts_with(&format!("{function}\t")))
                    .collect();
                assert_eq!(rows.len(), 3, "{function}");
                for (repeat, row) in rows.iter().enumerate() {
                    let fields: Vec<_> = row.split('\t').collect();
                    assert_eq!(fields.len(), 3);
                    assert_eq!(fields[1], repeat.to_string());
                    for bits in fields[2].split(',') {
                        assert_eq!(bits.len(), if suffix == "_f32" { 8 } else { 16 });
                        u64::from_str_radix(bits, 16)?;
                    }
                    assert_eq!(
                        fields[2].split(',').count(),
                        if suffix == "_u" { 2 } else { 1 }
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn reference_coverage() -> Result<(), Box<dyn core::error::Error>> {
        let mut cases = BTreeSet::new();
        let mut counts = BTreeMap::new();
        for row in generated()?.lines() {
            let (identity, _) = row.rsplit_once('\t').ok_or("missing result")?;
            assert!(cases.insert(identity.to_owned()), "duplicate {identity}");
            let function = row.split('\t').next().ok_or("missing function")?;
            *counts.entry(function.to_owned()).or_insert(0) += 1;
        }
        for function in [
            "value",
            "uncertainty",
            "relative_uncertainty",
            "unit",
            "is_exact",
            "measured",
            "name",
            "key",
        ] {
            assert_eq!(
                counts.get(function),
                Some(&ricemath_constants::Constant::ALL.len())
            );
        }
        for function in [
            "find",
            "from_key",
            "search",
            "list",
            "codata_year",
            "years",
            "value_in",
            "value_in_f32",
            "measured_in",
            "measured_in_f32",
            "is_exact_in",
            "change_in_sigma",
            "change_in_sigma_f32",
            "Measured.new",
            "Measured.exact",
            "Measured.value",
            "Measured.std_dev",
            "Error.NotFinite",
            "Error.OutOfRange",
            "UncertainError.BadStdDev",
        ] {
            assert!(counts.get(function).is_some_and(|n| *n >= 3));
        }
        Ok(())
    }
}
