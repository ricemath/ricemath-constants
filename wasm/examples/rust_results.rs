//! Prints the results of the Rust crate as lines of text with the bits of each number.
//! The Node replay (`wasm/js/test/replay.mjs`) compares the WebAssembly results with these lines.

use std::io::Write;

use ricemath_constants as rm;

fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

macro_rules! named {
    ($f:ident, $fu:ident) => {
        let m = rm::$fu();
        writeln!(
            std::io::stdout().lock(),
            "named\t{}\t{}\t{}",
            stringify!($f),
            bits(rm::$f()),
            bits(m.std_dev())
        )?;
    };
}

fn main() -> std::io::Result<()> {
    for (i, c) in rm::list().enumerate() {
        let m = rm::measured(c);
        writeln!(
            std::io::stdout().lock(),
            "constant\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            rm::key(c),
            bits(m.value()),
            bits(m.std_dev()),
            bits(rm::relative_uncertainty(c)),
            u8::from(rm::is_exact(c)),
            rm::unit(c),
            rm::name(c)
        )?;
        for y in rm::years() {
            let v = rm::measured_in(c, *y).map_or("err".to_string(), |m| {
                format!("{}\t{}", bits(m.value()), bits(m.std_dev()))
            });
            let x = rm::is_exact_in(c, *y).map_or("err".to_string(), |e| u8::from(e).to_string());
            writeln!(std::io::stdout().lock(), "year\t{i}\t{y}\t{v}\t{x}")?;
            for z in rm::years() {
                let s = rm::change_in_sigma(c, *y, *z).map_or("err".to_string(), bits);
                writeln!(std::io::stdout().lock(), "sigma\t{i}\t{y}\t{z}\t{s}")?;
            }
        }
    }
    writeln!(std::io::stdout().lock(), "year_main\t{}", rm::codata_year())?;
    writeln!(std::io::stdout().lock(), "years\t{:?}", rm::years())?;
    named!(speed_of_light, speed_of_light_u);
    named!(planck, planck_u);
    named!(reduced_planck, reduced_planck_u);
    named!(elementary_charge, elementary_charge_u);
    named!(boltzmann, boltzmann_u);
    named!(avogadro, avogadro_u);
    named!(gas_constant, gas_constant_u);
    named!(gravitation, gravitation_u);
    named!(electron_mass, electron_mass_u);
    named!(proton_mass, proton_mass_u);
    named!(neutron_mass, neutron_mass_u);
    named!(atomic_mass_constant, atomic_mass_constant_u);
    named!(fine_structure, fine_structure_u);
    named!(vacuum_permittivity, vacuum_permittivity_u);
    named!(vacuum_permeability, vacuum_permeability_u);
    named!(stefan_boltzmann, stefan_boltzmann_u);
    named!(rydberg, rydberg_u);
    named!(bohr_radius, bohr_radius_u);
    named!(bohr_magneton, bohr_magneton_u);
    named!(faraday, faraday_u);
    Ok(())
}
