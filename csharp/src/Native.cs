using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Constants;

[InlineArray(32)]
internal struct ArgumentText { private byte _e; }

[InlineArray(96)]
internal struct ReasonText { private byte _e; }

[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Kind;
    public ArgumentText Argument;
    public ReasonText Reason;
}

internal static partial class Native
{
    private const string L = Loader.LibraryName;

    [LibraryImport(L, EntryPoint = "rm_constants_value")]
    internal static partial int Value(uint c, out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_uncertainty")]
    internal static partial int Uncertainty(uint c, out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_relative_uncertainty")]
    internal static partial int RelativeUncertainty(uint c, out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_is_exact")]
    internal static partial int IsExact(uint c, out int v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_measured")]
    internal static partial int Measured(uint c, out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_unit")]
    internal static partial int Unit(uint c, byte[]? buf, nuint buf_len, out nuint needed, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_name")]
    internal static partial int Name(uint c, byte[]? buf, nuint buf_len, out nuint needed, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_key")]
    internal static partial int Key(uint c, byte[]? buf, nuint buf_len, out nuint needed, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_find")]
    internal static partial int Find(byte[] text, nuint text_len, out uint v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_from_key")]
    internal static partial int FromKey(byte[] text, nuint text_len, out uint v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_search")]
    internal static partial int Search(byte[] text, nuint text_len, uint[]? v, nuint out_len, out nuint count, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_list")]
    internal static partial int List(uint[]? v, nuint out_len, out nuint count, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_codata_year")]
    internal static partial int CodataYear(out ushort v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_years")]
    internal static partial int Years(ushort[]? v, nuint out_len, out nuint count, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_value_in")]
    internal static partial int ValueIn(uint c, ushort year, out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_measured_in")]
    internal static partial int MeasuredIn(uint c, ushort year, out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_is_exact_in")]
    internal static partial int IsExactIn(uint c, ushort year, out int v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_change_in_sigma")]
    internal static partial int ChangeInSigma(uint c, ushort from_year, ushort to_year, out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_speed_of_light")]
    internal static partial int SpeedOfLight(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_speed_of_light_u")]
    internal static partial int SpeedOfLightU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_planck")]
    internal static partial int Planck(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_planck_u")]
    internal static partial int PlanckU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_reduced_planck")]
    internal static partial int ReducedPlanck(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_reduced_planck_u")]
    internal static partial int ReducedPlanckU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_elementary_charge")]
    internal static partial int ElementaryCharge(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_elementary_charge_u")]
    internal static partial int ElementaryChargeU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_boltzmann")]
    internal static partial int Boltzmann(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_boltzmann_u")]
    internal static partial int BoltzmannU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_avogadro")]
    internal static partial int Avogadro(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_avogadro_u")]
    internal static partial int AvogadroU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_gas_constant")]
    internal static partial int GasConstant(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_gas_constant_u")]
    internal static partial int GasConstantU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_gravitation")]
    internal static partial int Gravitation(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_gravitation_u")]
    internal static partial int GravitationU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_electron_mass")]
    internal static partial int ElectronMass(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_electron_mass_u")]
    internal static partial int ElectronMassU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_proton_mass")]
    internal static partial int ProtonMass(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_proton_mass_u")]
    internal static partial int ProtonMassU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_neutron_mass")]
    internal static partial int NeutronMass(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_neutron_mass_u")]
    internal static partial int NeutronMassU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_atomic_mass_constant")]
    internal static partial int AtomicMassConstant(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_atomic_mass_constant_u")]
    internal static partial int AtomicMassConstantU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_fine_structure")]
    internal static partial int FineStructure(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_fine_structure_u")]
    internal static partial int FineStructureU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_vacuum_permittivity")]
    internal static partial int VacuumPermittivity(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_vacuum_permittivity_u")]
    internal static partial int VacuumPermittivityU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_vacuum_permeability")]
    internal static partial int VacuumPermeability(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_vacuum_permeability_u")]
    internal static partial int VacuumPermeabilityU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_stefan_boltzmann")]
    internal static partial int StefanBoltzmann(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_stefan_boltzmann_u")]
    internal static partial int StefanBoltzmannU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_rydberg")]
    internal static partial int Rydberg(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_rydberg_u")]
    internal static partial int RydbergU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_bohr_radius")]
    internal static partial int BohrRadius(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_bohr_radius_u")]
    internal static partial int BohrRadiusU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_bohr_magneton")]
    internal static partial int BohrMagneton(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_bohr_magneton_u")]
    internal static partial int BohrMagnetonU(out double value, out double std_dev, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_faraday")]
    internal static partial int Faraday(out double v, ref Detail detail);

    [LibraryImport(L, EntryPoint = "rm_constants_faraday_u")]
    internal static partial int FaradayU(out double value, out double std_dev, ref Detail detail);

}
