import RiceMathConstants

do {
    print(try Codata.speedOfLight())
    let m = try Codata.measured(try Codata.fromKey("electron_mass"))
    print(m.value, "+/-", m.stdDev)
    print(try Codata.unit(try Codata.fromKey("electron_mass")))
    _ = try Codata.valueIn(try Codata.fromKey("planck"), 2018)
} catch let e as ConstantsError {
    print(e.kind, e.argument, e.reason)
}
