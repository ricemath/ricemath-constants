"""pyrmathconstants: the CODATA physical constants with their standard uncertainty.

Each function calls the ricemath-constants C library through ctypes. A constant is
an int (its index in the table) or its key as text, for example ``"planck"``.
Errors are ``ConstantsError`` (a ``ValueError``); ``ConstantsOverflowError`` is
also an ``OverflowError``.

Example:
    >>> import pyrmathconstants as rm
    >>> rm.speed_of_light()
    299792458.0
"""

from __future__ import annotations

import builtins
import ctypes
import os
import sys
import typing
from pathlib import Path
from typing import Any

# Number forms: generated imports begin.
from pyrmathconstants._number_forms import atomic_mass_constant_f32 as atomic_mass_constant_f32
from pyrmathconstants._number_forms import avogadro_f32 as avogadro_f32
from pyrmathconstants._number_forms import bohr_magneton_f32 as bohr_magneton_f32
from pyrmathconstants._number_forms import bohr_radius_f32 as bohr_radius_f32
from pyrmathconstants._number_forms import boltzmann_f32 as boltzmann_f32
from pyrmathconstants._number_forms import change_in_sigma_f32 as change_in_sigma_f32
from pyrmathconstants._number_forms import electron_mass_f32 as electron_mass_f32
from pyrmathconstants._number_forms import elementary_charge_f32 as elementary_charge_f32
from pyrmathconstants._number_forms import faraday_f32 as faraday_f32
from pyrmathconstants._number_forms import fine_structure_f32 as fine_structure_f32
from pyrmathconstants._number_forms import gas_constant_f32 as gas_constant_f32
from pyrmathconstants._number_forms import gravitation_f32 as gravitation_f32
from pyrmathconstants._number_forms import measured_in_f32 as measured_in_f32
from pyrmathconstants._number_forms import neutron_mass_f32 as neutron_mass_f32
from pyrmathconstants._number_forms import planck_f32 as planck_f32
from pyrmathconstants._number_forms import proton_mass_f32 as proton_mass_f32
from pyrmathconstants._number_forms import reduced_planck_f32 as reduced_planck_f32
from pyrmathconstants._number_forms import rydberg_f32 as rydberg_f32
from pyrmathconstants._number_forms import speed_of_light_f32 as speed_of_light_f32
from pyrmathconstants._number_forms import stefan_boltzmann_f32 as stefan_boltzmann_f32
from pyrmathconstants._number_forms import vacuum_permeability_f32 as vacuum_permeability_f32
from pyrmathconstants._number_forms import vacuum_permittivity_f32 as vacuum_permittivity_f32
from pyrmathconstants._number_forms import value_in_f32 as value_in_f32

# Number forms: generated imports end.

__version__ = "0.1.0"

__all__ = [
    "ConstantRef",
    "ConstantsError",
    "ConstantsOverflowError",
    "Measured",
    "change_in_sigma",
    "change_in_sigma_batch",
    "codata_year",
    "find",
    "from_key",
    "is_exact",
    "is_exact_in",
    "key",
    "list",
    "measured",
    "measured_in",
    "name",
    "relative_uncertainty",
    "relative_uncertainty_batch",
    "search",
    "uncertainty",
    "uncertainty_batch",
    "unit",
    "value",
    "value_batch",
    "value_in",
    "value_in_batch",
    "years",
]

ConstantRef = int | str
"""A constant: its index (int) or its key or name as text (str)."""

_Ints = builtins.list[int]
_Args = builtins.list[Any]
_KINDS = {1: "invalid_input", 2: "length", 3: "overflow", 4: "null_pointer", 5: "internal"}


class ConstantsError(ValueError):
    """An input that the library rejects.

    Fields: ``kind`` (``invalid_input``, ``length``, ``overflow``, ``null_pointer`` or
    ``internal``), ``name`` (the argument) and ``reason`` (the rule that failed).
    """

    def __init__(self, kind: str, name: str, reason: str) -> None:
        super().__init__(f"{name}: {reason}")
        self.kind = kind
        self.name = name
        self.reason = reason
        self.index: int | None = None


class ConstantsOverflowError(ConstantsError, OverflowError):
    """A number too large for its type. It is a ``ConstantsError`` and an ``OverflowError``."""


def _error(kind: str, name: str, reason: str) -> ConstantsError:
    if kind == "overflow":
        return ConstantsOverflowError(kind, name, reason)
    return ConstantsError(kind, name, reason)


class Measured(typing.NamedTuple):
    """A value with its standard uncertainty, in the unit of the constant."""

    value: float
    std_dev: float


class _Detail(ctypes.Structure):
    _fields_ = [
        ("kind", ctypes.c_int32),
        ("argument", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 96),
    ]


def _load() -> ctypes.CDLL:
    here = Path(__file__).resolve().parent
    names = {"win32": "ricemath_constants_capi.dll", "darwin": "libricemath_constants_capi.dylib"}
    file = names.get(sys.platform, "libricemath_constants_capi.so")
    path = os.environ.get("PYRMATHCONSTANTS_LIB") or here / file
    packaged = here / "_lib" / file
    if not os.environ.get("PYRMATHCONSTANTS_LIB") and packaged.exists():
        path = packaged
    return ctypes.CDLL(str(path))


_lib = _load()
_u32, _u16, _sz = ctypes.c_uint32, ctypes.c_uint16, ctypes.c_size_t
_dp = ctypes.POINTER(_Detail)


def _bind(fn: str, args: _Args) -> Any:
    return ctypes.CFUNCTYPE(ctypes.c_int32, *args, _dp)((fn, _lib))


def _check(status: int, detail: _Detail) -> None:
    if status != 0:
        kind = _KINDS.get(status, "internal")
        raise _error(
            kind,
            detail.argument.decode("utf-8", "replace"),
            detail.reason.decode("utf-8", "replace"),
        )


def _call(fn: str, args: _Args, *values: object) -> None:
    detail = _Detail()
    f = _bind(fn, args)
    _check(f(*values, ctypes.byref(detail)), detail)


def _int(argument: str, v: object, high: int) -> int:
    if isinstance(v, bool) or not isinstance(v, int):
        raise _error("invalid_input", argument, "must be an integer")
    if v < 0 or v > high:
        raise _error("overflow", argument, f"must be in 0..{high}")
    return v


def _index(c: ConstantRef) -> int:
    if isinstance(c, str):
        return find(c)
    return _int("c", c, 0xFFFFFFFF)


def _text(argument: str, s: str) -> bytes:
    if not isinstance(s, str):
        raise _error("invalid_input", argument, "must be text")
    try:
        return s.encode("utf-8")
    except UnicodeEncodeError:
        raise _error("invalid_input", argument, "must be valid Unicode text") from None


def _get_double0(fn: str) -> float:
    out = ctypes.c_double()
    _call(fn, [ctypes.POINTER(ctypes.c_double)], ctypes.byref(out))
    return out.value


def _get_pair0(fn: str) -> Measured:
    a, b = ctypes.c_double(), ctypes.c_double()
    d = ctypes.POINTER(ctypes.c_double)
    _call(fn, [d, d], ctypes.byref(a), ctypes.byref(b))
    return Measured(a.value, b.value)


def _get_double(fn: str, c: ConstantRef) -> float:
    out = ctypes.c_double()
    _call(fn, [_u32, ctypes.POINTER(ctypes.c_double)], _index(c), ctypes.byref(out))
    return out.value


def _get_text(fn: str, c: ConstantRef) -> str:
    index = _index(c)
    size = 256
    while True:
        buf = ctypes.create_string_buffer(size)
        needed = _sz()
        detail = _Detail()
        f = _bind(fn, [_u32, ctypes.c_char_p, _sz, ctypes.POINTER(_sz)])
        status = f(index, buf, size, ctypes.byref(needed), ctypes.byref(detail))
        if status == 2 and needed.value + 1 > size:
            size = needed.value + 1
            continue
        _check(status, detail)
        return buf.value.decode("utf-8")


def _get_uints(fn: str, args: _Args, *values: object) -> _Ints:
    ctype = _u16 if fn.endswith("years") else _u32
    size = 512
    while True:
        out = (ctype * size)()
        count = _sz()
        detail = _Detail()
        f = _bind(fn, args)
        status = f(*values, out, size, ctypes.byref(count), ctypes.byref(detail))
        if status == 2 and count.value > size:
            size = count.value
            continue
        _check(status, detail)
        return [out[i] for i in range(min(count.value, size))]


def value(c: ConstantRef) -> float:
    """The value of constant ``c``, in its unit (see ``unit``).

    Example:
        >>> value("speed_of_light")
        299792458.0
    """
    return _get_double("rm_constants_value", c)


def uncertainty(c: ConstantRef) -> float:
    """The standard uncertainty of ``c``, in its unit. It is 0.0 for an exact constant.

    Example:
        >>> uncertainty("planck")
        0.0
    """
    return _get_double("rm_constants_uncertainty", c)


def relative_uncertainty(c: ConstantRef) -> float:
    """The relative standard uncertainty of ``c``. It has no unit.

    Example:
        >>> relative_uncertainty("speed_of_light")
        0.0
    """
    return _get_double("rm_constants_relative_uncertainty", c)


def unit(c: ConstantRef) -> str:
    """The unit of ``c`` as text, for example ``m s-1``. A number with no unit gives ``1``.

    Example:
        >>> unit("speed_of_light")
        'm s-1'
    """
    return _get_text("rm_constants_unit", c)


def is_exact(c: ConstantRef) -> bool:
    """True when ``c`` is exact (no uncertainty).

    Example:
        >>> is_exact("speed_of_light")
        True
    """
    out = ctypes.c_int32()
    _call(
        "rm_constants_is_exact",
        [_u32, ctypes.POINTER(ctypes.c_int32)],
        _index(c),
        ctypes.byref(out),
    )
    return out.value != 0


def measured(c: ConstantRef) -> Measured:
    """The value and the standard uncertainty of ``c``, in its unit.

    Example:
        >>> measured("speed_of_light")
        Measured(value=299792458.0, std_dev=0.0)
    """
    a, b = ctypes.c_double(), ctypes.c_double()
    d = ctypes.POINTER(ctypes.c_double)
    _call("rm_constants_measured", [_u32, d, d], _index(c), ctypes.byref(a), ctypes.byref(b))
    return Measured(a.value, b.value)


def name(c: ConstantRef) -> str:
    """The name of ``c`` in plain words.

    Example:
        >>> name("speed_of_light")
        'speed of light in vacuum'
    """
    return _get_text("rm_constants_name", c)


def key(c: ConstantRef) -> str:
    """The key of ``c`` in snake case.

    Example:
        >>> key(0)
        'speed_of_light'
    """
    return _get_text("rm_constants_key", c)


def _find(fn: str, argument: str, text: str) -> int:
    raw = _text(argument, text)
    out = _u32()
    _call(fn, [ctypes.c_char_p, _sz, ctypes.POINTER(_u32)], raw, len(raw), ctypes.byref(out))
    return out.value


def find(text: str) -> int:
    """The index of the constant that matches ``text`` (key, symbol or name).

    Example:
        >>> find("speed_of_light")
        0
    """
    return _find("rm_constants_find", "text", text)


def from_key(key_text: str) -> int:
    """The index of the constant with this exact key (case-sensitive).

    Example:
        >>> from_key("speed_of_light")
        0
    """
    return _find("rm_constants_from_key", "text", key_text)


def search(text: str) -> _Ints:
    """The indexes of the constants that match ``text``. An empty text matches all.

    Example:
        >>> search("") == list()
        True
    """
    raw = _text("text", text)
    total = len(list())
    out = (_u32 * max(total, 1))()
    count = _sz()
    _call(
        "rm_constants_search",
        [ctypes.c_char_p, _sz, ctypes.POINTER(_u32), _sz, ctypes.POINTER(_sz)],
        raw,
        len(raw),
        out,
        total,
        ctypes.byref(count),
    )
    return [out[i] for i in range(min(count.value, total))]


def list() -> _Ints:
    """The indexes of all constants, in the order of the table.

    Example:
        >>> list()[:2]
        [0, 1]
    """
    return _get_uints("rm_constants_list", [ctypes.POINTER(_u32), _sz, ctypes.POINTER(_sz)])


def codata_year() -> int:
    """The year of the CODATA adjustment of the main table.

    Example:
        >>> codata_year()
        2022
    """
    out = _u16()
    _call("rm_constants_codata_year", [ctypes.POINTER(_u16)], ctypes.byref(out))
    return out.value


def years() -> _Ints:
    """The years of the adjustments that the library has, from the oldest.

    Example:
        >>> years()[-1] == codata_year()
        True
    """
    return _get_uints("rm_constants_years", [ctypes.POINTER(_u16), _sz, ctypes.POINTER(_sz)])


def value_in(c: ConstantRef, year: int) -> float:
    """The value of ``c`` in the adjustment of ``year``, in its unit.

    Example:
        >>> value_in("speed_of_light", 2014)
        299792458.0
    """
    out = ctypes.c_double()
    _call(
        "rm_constants_value_in",
        [_u32, _u16, ctypes.POINTER(ctypes.c_double)],
        _index(c),
        _int("year", year, 0xFFFF),
        ctypes.byref(out),
    )
    return out.value


def measured_in(c: ConstantRef, year: int) -> Measured:
    """The value and standard uncertainty of ``c`` in the adjustment of ``year``.

    Example:
        >>> measured_in("speed_of_light", 2014).std_dev
        0.0
    """
    a, b = ctypes.c_double(), ctypes.c_double()
    d = ctypes.POINTER(ctypes.c_double)
    _call(
        "rm_constants_measured_in",
        [_u32, _u16, d, d],
        _index(c),
        _int("year", year, 0xFFFF),
        ctypes.byref(a),
        ctypes.byref(b),
    )
    return Measured(a.value, b.value)


def is_exact_in(c: ConstantRef, year: int) -> bool:
    """True when ``c`` is exact in the adjustment of ``year``.

    Example:
        >>> is_exact_in("speed_of_light", 2014)
        True
    """
    out = ctypes.c_int32()
    _call(
        "rm_constants_is_exact_in",
        [_u32, _u16, ctypes.POINTER(ctypes.c_int32)],
        _index(c),
        _int("year", year, 0xFFFF),
        ctypes.byref(out),
    )
    return out.value != 0


def change_in_sigma(c: ConstantRef, from_year: int, to_year: int) -> float:
    """The change of ``c`` between two adjustments, in units of the earlier standard uncertainty.

    Example:
        >>> change_in_sigma("electron_mass", 2014, 2022) > 0
        True
    """
    out = ctypes.c_double()
    _call(
        "rm_constants_change_in_sigma",
        [_u32, _u16, _u16, ctypes.POINTER(ctypes.c_double)],
        _index(c),
        _int("from_year", from_year, 0xFFFF),
        _int("to_year", to_year, 0xFFFF),
        ctypes.byref(out),
    )
    return out.value


def speed_of_light() -> float:
    """The value of the speed of light in vacuum, in m s-1.

    Example:
        >>> speed_of_light() == value("speed_of_light")
        True
    """
    return _get_double0("rm_constants_speed_of_light")


def speed_of_light_u() -> Measured:
    """The value and standard uncertainty of the speed of light in vacuum, both in m s-1.

    Example:
        >>> speed_of_light_u().value == speed_of_light()
        True
    """
    return _get_pair0("rm_constants_speed_of_light_u")


def planck() -> float:
    """The value of the Planck constant, in J Hz-1.

    Example:
        >>> planck() == value("planck")
        True
    """
    return _get_double0("rm_constants_planck")


def planck_u() -> Measured:
    """The value and standard uncertainty of the Planck constant, both in J Hz-1.

    Example:
        >>> planck_u().value == planck()
        True
    """
    return _get_pair0("rm_constants_planck_u")


def reduced_planck() -> float:
    """The value of the reduced Planck constant, in Js.

    Example:
        >>> reduced_planck() == value("hbar")
        True
    """
    return _get_double0("rm_constants_reduced_planck")


def reduced_planck_u() -> Measured:
    """The value and standard uncertainty of the reduced Planck constant, both in Js.

    Example:
        >>> reduced_planck_u().value == reduced_planck()
        True
    """
    return _get_pair0("rm_constants_reduced_planck_u")


def elementary_charge() -> float:
    """The value of the elementary charge, in C.

    Example:
        >>> elementary_charge() == value("elementary_charge")
        True
    """
    return _get_double0("rm_constants_elementary_charge")


def elementary_charge_u() -> Measured:
    """The value and standard uncertainty of the elementary charge, both in C.

    Example:
        >>> elementary_charge_u().value == elementary_charge()
        True
    """
    return _get_pair0("rm_constants_elementary_charge_u")


def boltzmann() -> float:
    """The value of the Boltzmann constant, in J K-1.

    Example:
        >>> boltzmann() == value("boltzmann_constant")
        True
    """
    return _get_double0("rm_constants_boltzmann")


def boltzmann_u() -> Measured:
    """The value and standard uncertainty of the Boltzmann constant, both in J K-1.

    Example:
        >>> boltzmann_u().value == boltzmann()
        True
    """
    return _get_pair0("rm_constants_boltzmann_u")


def avogadro() -> float:
    """The value of the Avogadro constant, in mol-1.

    Example:
        >>> avogadro() == value("avogadro_constant")
        True
    """
    return _get_double0("rm_constants_avogadro")


def avogadro_u() -> Measured:
    """The value and standard uncertainty of the Avogadro constant, both in mol-1.

    Example:
        >>> avogadro_u().value == avogadro()
        True
    """
    return _get_pair0("rm_constants_avogadro_u")


def gas_constant() -> float:
    """The value of the molar gas constant, in J mol-1 K-1.

    Example:
        >>> gas_constant() == value("molar_gas_constant")
        True
    """
    return _get_double0("rm_constants_gas_constant")


def gas_constant_u() -> Measured:
    """The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1.

    Example:
        >>> gas_constant_u().value == gas_constant()
        True
    """
    return _get_pair0("rm_constants_gas_constant_u")


def gravitation() -> float:
    """The value of the Newtonian constant of gravitation, in m3 kg-1 s-2.

    Example:
        >>> gravitation() == value("newtonian_gravitation")
        True
    """
    return _get_double0("rm_constants_gravitation")


def gravitation_u() -> Measured:
    """The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2.

    Example:
        >>> gravitation_u().value == gravitation()
        True
    """
    return _get_pair0("rm_constants_gravitation_u")


def electron_mass() -> float:
    """The value of the electron mass, in kg.

    Example:
        >>> electron_mass() == value("electron_mass")
        True
    """
    return _get_double0("rm_constants_electron_mass")


def electron_mass_u() -> Measured:
    """The value and standard uncertainty of the electron mass, both in kg.

    Example:
        >>> electron_mass_u().value == electron_mass()
        True
    """
    return _get_pair0("rm_constants_electron_mass_u")


def proton_mass() -> float:
    """The value of the proton mass, in kg.

    Example:
        >>> proton_mass() == value("proton_mass")
        True
    """
    return _get_double0("rm_constants_proton_mass")


def proton_mass_u() -> Measured:
    """The value and standard uncertainty of the proton mass, both in kg.

    Example:
        >>> proton_mass_u().value == proton_mass()
        True
    """
    return _get_pair0("rm_constants_proton_mass_u")


def neutron_mass() -> float:
    """The value of the neutron mass, in kg.

    Example:
        >>> neutron_mass() == value("neutron_mass")
        True
    """
    return _get_double0("rm_constants_neutron_mass")


def neutron_mass_u() -> Measured:
    """The value and standard uncertainty of the neutron mass, both in kg.

    Example:
        >>> neutron_mass_u().value == neutron_mass()
        True
    """
    return _get_pair0("rm_constants_neutron_mass_u")


def atomic_mass_constant() -> float:
    """The value of the atomic mass constant, in kg.

    Example:
        >>> atomic_mass_constant() == value("atomic_mass_constant")
        True
    """
    return _get_double0("rm_constants_atomic_mass_constant")


def atomic_mass_constant_u() -> Measured:
    """The value and standard uncertainty of the atomic mass constant, both in kg.

    Example:
        >>> atomic_mass_constant_u().value == atomic_mass_constant()
        True
    """
    return _get_pair0("rm_constants_atomic_mass_constant_u")


def fine_structure() -> float:
    """The value of the fine-structure constant, in 1.

    Example:
        >>> fine_structure() == value("fine_structure_constant")
        True
    """
    return _get_double0("rm_constants_fine_structure")


def fine_structure_u() -> Measured:
    """The value and standard uncertainty of the fine-structure constant, both in 1.

    Example:
        >>> fine_structure_u().value == fine_structure()
        True
    """
    return _get_pair0("rm_constants_fine_structure_u")


def vacuum_permittivity() -> float:
    """The value of the vacuum electric permittivity, in F m-1.

    Example:
        >>> vacuum_permittivity() == value("epsilon_0")
        True
    """
    return _get_double0("rm_constants_vacuum_permittivity")


def vacuum_permittivity_u() -> Measured:
    """The value and standard uncertainty of the vacuum electric permittivity, both in F m-1.

    Example:
        >>> vacuum_permittivity_u().value == vacuum_permittivity()
        True
    """
    return _get_pair0("rm_constants_vacuum_permittivity_u")


def vacuum_permeability() -> float:
    """The value of the vacuum magnetic permeability, in N A-2.

    Example:
        >>> vacuum_permeability() == value("mu_0")
        True
    """
    return _get_double0("rm_constants_vacuum_permeability")


def vacuum_permeability_u() -> Measured:
    """The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2.

    Example:
        >>> vacuum_permeability_u().value == vacuum_permeability()
        True
    """
    return _get_pair0("rm_constants_vacuum_permeability_u")


def stefan_boltzmann() -> float:
    """The value of the Stefan-Boltzmann constant, in W m-2 K-4.

    Example:
        >>> stefan_boltzmann() == value("stefan_boltzmann_constant")
        True
    """
    return _get_double0("rm_constants_stefan_boltzmann")


def stefan_boltzmann_u() -> Measured:
    """The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4.

    Example:
        >>> stefan_boltzmann_u().value == stefan_boltzmann()
        True
    """
    return _get_pair0("rm_constants_stefan_boltzmann_u")


def rydberg() -> float:
    """The value of the Rydberg constant, in m-1.

    Example:
        >>> rydberg() == value("rydberg_constant")
        True
    """
    return _get_double0("rm_constants_rydberg")


def rydberg_u() -> Measured:
    """The value and standard uncertainty of the Rydberg constant, both in m-1.

    Example:
        >>> rydberg_u().value == rydberg()
        True
    """
    return _get_pair0("rm_constants_rydberg_u")


def bohr_radius() -> float:
    """The value of the Bohr radius, in m.

    Example:
        >>> bohr_radius() == value("bohr_radius")
        True
    """
    return _get_double0("rm_constants_bohr_radius")


def bohr_radius_u() -> Measured:
    """The value and standard uncertainty of the Bohr radius, both in m.

    Example:
        >>> bohr_radius_u().value == bohr_radius()
        True
    """
    return _get_pair0("rm_constants_bohr_radius_u")


def bohr_magneton() -> float:
    """The value of the Bohr magneton, in J T-1.

    Example:
        >>> bohr_magneton() == value("bohr_magneton")
        True
    """
    return _get_double0("rm_constants_bohr_magneton")


def bohr_magneton_u() -> Measured:
    """The value and standard uncertainty of the Bohr magneton, both in J T-1.

    Example:
        >>> bohr_magneton_u().value == bohr_magneton()
        True
    """
    return _get_pair0("rm_constants_bohr_magneton_u")


def faraday() -> float:
    """The value of the Faraday constant, in C mol-1.

    Example:
        >>> faraday() == value("faraday_constant")
        True
    """
    return _get_double0("rm_constants_faraday")


def faraday_u() -> Measured:
    """The value and standard uncertainty of the Faraday constant, both in C mol-1.

    Example:
        >>> faraday_u().value == faraday()
        True
    """
    return _get_pair0("rm_constants_faraday_u")


__all__ = [
    "ConstantsError",
    "ConstantsOverflowError",
    "Measured",
    "atomic_mass_constant",
    "atomic_mass_constant_u",
    "avogadro",
    "avogadro_u",
    "bohr_magneton",
    "bohr_magneton_u",
    "bohr_radius",
    "bohr_radius_u",
    "boltzmann",
    "boltzmann_u",
    "change_in_sigma",
    "codata_year",
    "electron_mass",
    "electron_mass_u",
    "elementary_charge",
    "elementary_charge_u",
    "faraday",
    "faraday_u",
    "find",
    "fine_structure",
    "fine_structure_u",
    "from_key",
    "gas_constant",
    "gas_constant_u",
    "gravitation",
    "gravitation_u",
    "is_exact",
    "is_exact_in",
    "key",
    "list",
    "measured",
    "measured_in",
    "name",
    "neutron_mass",
    "neutron_mass_u",
    "planck",
    "planck_u",
    "proton_mass",
    "proton_mass_u",
    "reduced_planck",
    "reduced_planck_u",
    "relative_uncertainty",
    "rydberg",
    "rydberg_u",
    "search",
    "speed_of_light",
    "speed_of_light_u",
    "stefan_boltzmann",
    "stefan_boltzmann_u",
    "uncertainty",
    "unit",
    "vacuum_permeability",
    "vacuum_permeability_u",
    "vacuum_permittivity",
    "vacuum_permittivity_u",
    "value",
    "value_in",
    "years",
]

<<<<<<< HEAD

def _batch_output(out: Any) -> memoryview[float]:
    """Validate and flatten the caller's writable native double buffer."""
    view = memoryview(out)
    if view.readonly or not view.c_contiguous or view.format not in ("d", "@d", "=d", "<d" if sys.byteorder == "little" else ">d"):
        raise _error("invalid_input", "out", "must be a writable contiguous native double buffer")
    return view.cast("B").cast("d")


def _batch_lengths(n: int, *columns: tuple[str, Any]) -> None:
    """Reject mismatched columns before the batch writes any output."""
    for name, values in columns:
        if len(values) != n:
            raise _error("length", name, "all slice lengths must equal c length")


# Batch inputs are constant references and integer years; out is a writable double buffer.
def _batch(fn: str, c: Any, out: Any, *year_columns: tuple[str, Any]) -> None:
    """One C call; all failed rows become NaN, and the raised error has an index."""
    constants = builtins.list(c)
    n = len(constants)
    view = _batch_output(out)
    columns = [(name, builtins.list(values)) for name, values in year_columns]
    _batch_lengths(n, ("out", view), *columns)
    conversion = None
    arrays = []
    for name, values, ctype in (("c", constants, _u32), *((name, values, _u16) for name, values in columns)):
        converted = []
        for i, v in enumerate(values):
            try:
                converted.append(_index(v) if name == "c" else _int(name, v, 0xFFFF))
            except ConstantsError as conversion_error:
                converted.append(0xFFFFFFFF if name == "c" else 0)
                if conversion is None or i < conversion[0]:
                    conversion = (i, conversion_error)
        arrays.append((ctype * n)(*converted))
    dest = (ctypes.c_double * n).from_buffer(view)
    args: _Args = []
    call_values: _Args = []
    for i, a in enumerate(arrays):
        args.append(ctypes.POINTER(a._type_))
        call_values.append(a)
        if i == 0:
            args.append(_sz)
            call_values.append(n)
    args.extend([ctypes.POINTER(ctypes.c_double), _sz, ctypes.POINTER(_sz)])
    failed, detail = _sz(), _Detail()
    status = _bind(fn, args)(*call_values, dest, n, ctypes.byref(failed), ctypes.byref(detail))
    if status:
        if conversion is not None and conversion[0] == failed.value:
            result_error = conversion[1]
        else:
            result_error = _error(_KINDS.get(status, "internal"), detail.argument.decode(), detail.reason.decode())
        result_error.index = failed.value
        raise result_error


def value_batch(c: Any, out: Any) -> None:
    """Write scalar values into any writable contiguous native double buffer.

    Example:
        >>> from array import array
        >>> out = array("d", [0.0])
        >>> value_batch(['planck'], out)
    """
    _batch("rm_constants_value_batch", c, out)


def uncertainty_batch(c: Any, out: Any) -> None:
    """Write scalar standard uncertainties into a double buffer.

    Example:
        >>> from array import array
        >>> out = array("d", [0.0])
        >>> uncertainty_batch(['planck'], out)
    """
    _batch("rm_constants_uncertainty_batch", c, out)


def relative_uncertainty_batch(c: Any, out: Any) -> None:
    """Write scalar relative uncertainties into a double buffer.

    Example:
        >>> from array import array
        >>> out = array("d", [0.0])
        >>> relative_uncertainty_batch(['planck'], out)
    """
    _batch("rm_constants_relative_uncertainty_batch", c, out)


def value_in_batch(c: Any, year: Any, out: Any) -> None:
    """Write adjustment values; raise the first indexed error after processing all rows.

    Example:
        >>> from array import array
        >>> out = array("d", [0.0])
        >>> value_in_batch(['planck'], [codata_year()], out)
    """
    _batch("rm_constants_value_in_batch", c, out, ("year", year))


def change_in_sigma_batch(c: Any, from_year: Any, to_year: Any, out: Any) -> None:
    """Write changes in uncertainty units; failures get NaN and the first error has index.

    Example:
        >>> from array import array
        >>> out = array("d", [0.0])
        >>> change_in_sigma_batch(['fine_structure_constant'], [years()[0]], [codata_year()], out)
    """
    _batch("rm_constants_change_in_sigma_batch", c, out, ("from_year", from_year), ("to_year", to_year))
=======
__all__ += [name for name in globals() if name.endswith("_f32")]
>>>>>>> 0e849b75b42a210e75b41d0cefeb28bef20346cd
