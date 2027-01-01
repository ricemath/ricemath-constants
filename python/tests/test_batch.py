"""Batch boundaries preserve scalar bits in caller-owned double buffers."""
import array
import ctypes
import math
import struct
import unittest
from collections.abc import Callable, Sequence
from typing import Any

import pyrmathconstants as rm


class BatchTests(unittest.TestCase):
    def test_scalar_bits_at_requested_lengths(self) -> None:
        for n in (0, 1, 63, 64, 65, 200):
            constants: Sequence[rm.ConstantRef] = (rm.list() * (n + 1))[:n]
            years = [rm.codata_year()] * n
            for batch, scalar in ((rm.value_batch, rm.value),
                                  (rm.uncertainty_batch, rm.uncertainty),
                                  (rm.relative_uncertainty_batch, rm.relative_uncertainty)):
                out: Any = array.array('d', [math.nan] * n)
                batch(constants, out)
                self.assertEqual(out.tobytes(), b''.join(struct.pack('d', scalar(c)) for c in constants))
            out = (ctypes.c_double * n)()
            rm.value_in_batch(constants, years, out)
            self.assertEqual(bytes(out), b''.join(struct.pack('d', rm.value_in(c, y))
                                                 for c, y in zip(constants, years)))
            constants = ['fine_structure_constant'] * n
            start = [rm.years()[0]] * n
            rm.change_in_sigma_batch(constants, start, years, memoryview(out))
            self.assertEqual(bytes(out), b''.join(struct.pack('d', rm.change_in_sigma(c, a, b))
                                                 for c, a, b in zip(constants, start, years)))

    def test_invalid_elements_and_first_error(self) -> None:
        for bad in (math.nan, math.inf, -1, 'unknown constant'):
            for batch in (rm.value_batch, rm.uncertainty_batch, rm.relative_uncertainty_batch):
                out: Any = array.array('d', [math.inf] * 3)
                with self.assertRaises(rm.ConstantsError) as error:
                    batch(['planck', bad, 'planck'], out)
                self.assertEqual(error.exception.index, 1)
                self.assertTrue(math.isnan(out[1]))
                self.assertEqual(out[0].hex(), out[2].hex())
                self.assertTrue(math.isfinite(out[2]))
        for bad in (math.nan, math.inf, 0, -1):
            out = array.array('d', [math.inf] * 3)
            with self.assertRaises(rm.ConstantsError) as error:
                rm.value_in_batch(['planck'] * 3, [rm.codata_year(), bad, rm.codata_year()], out)
            self.assertEqual(error.exception.index, 1)
            self.assertTrue(math.isnan(out[1]))
            with self.assertRaises(rm.ConstantsError) as error:
                rm.change_in_sigma_batch(['fine_structure_constant'] * 3,
                                         [rm.years()[0]] * 3, [rm.codata_year(), bad, 0], out)
            self.assertEqual(error.exception.index, 1)
            self.assertTrue(math.isfinite(out[0]))
            self.assertTrue(math.isnan(out[1]))
            self.assertTrue(math.isnan(out[2]))

    def test_lengths_and_buffer_validation(self) -> None:
        out = array.array('d', [math.inf])
        calls: list[Callable[[], None]] = [lambda: rm.value_batch([], out),
                 lambda: rm.uncertainty_batch([], out),
                 lambda: rm.relative_uncertainty_batch([], out),
                 lambda: rm.value_in_batch(['planck'], [], out),
                 lambda: rm.value_in_batch([], [], out),
                 lambda: rm.change_in_sigma_batch(['planck'], [], [0], out),
                 lambda: rm.change_in_sigma_batch(['planck'], [0], [], out),
                 lambda: rm.change_in_sigma_batch([], [], [], out)]
        for call in calls:
            with self.assertRaises(rm.ConstantsError):
                call()
            self.assertTrue(math.isinf(out[0]))
        for buffer in (b'12345678', array.array('f', [0]), memoryview(array.array('d', [0] * 4))[::2]):
            with self.assertRaises(rm.ConstantsError):
                rm.value_batch(['planck'], buffer)


if __name__ == '__main__':
    unittest.main()
