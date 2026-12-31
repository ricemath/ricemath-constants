//! scratch
use ricemath_constants::*;
#[test]
fn p() {
    let c = Constant::ElectronMass;
    println!("A {:e} {:?} {}", value(c), value(c), unit(c));
    println!("B {:?}", find("c"));
    println!("B2 {:?} {}", find("fine_structure"), key(Constant::FineStructureConstant));
    println!("B3 {}", find("nothing here").unwrap_err());
    let mut out = [Constant::SpeedOfLight; 8];
    let n = search("neutron mass", &mut out);
    println!("S {n} {:?}", out.iter().take(n.min(8)).map(|c| key(*c)).collect::<Vec<_>>());
    println!("S2 {}", search("", &mut out));
    println!("U {:e} {:e} {:e}", value(Constant::ProtonMass), uncertainty(Constant::ProtonMass), relative_uncertainty(Constant::ProtonMass));
    println!("U2 {:?} {:?}", uncertainty(Constant::Planck), relative_uncertainty(Constant::Planck));
    println!("U3 {:?}", measured(Constant::ProtonMass));
    println!("Y {:?} {:?} {:?}", value_in(Constant::Planck,2014), value_in(Constant::Planck,2022), years());
    println!("Y2 {:?}", value_in(Constant::Planck,2018));
    println!("Y3 {:?} {:?}", change_in_sigma(Constant::NewtonianGravitation,2014,2022), change_in_sigma(Constant::Planck,2022,2014));
    println!("Y4 {:?}", value_in(Constant::ProtonMass,2018).unwrap_err().to_string());
    println!("E {} {}", is_exact(Constant::Planck), is_exact_in(Constant::Planck, 2014).unwrap());
    println!("E2 {:?}", Constant::ALL.iter().filter(|c| is_exact(**c)).map(|c| key(*c)).collect::<Vec<_>>());
    println!("G {:?} {:e} {:e}", unit(Constant::NewtonianGravitation), value(Constant::NewtonianGravitation), relative_uncertainty(Constant::NewtonianGravitation));
    println!("K {:?} {:?}", find("k"), find("mu"));
}
