"""Standalone standard-library tests of the double-buffer table interface."""

import math
import struct
import unittest
from array import array

import pyrmathellipticmodular as em
from pyrmathellipticmodular._errors import InvalidInputError

NAMES = ("ellipk", "ellipe", "nome", "parameter_from_nome")


class BatchBuffers(unittest.TestCase):
    def test_scalar_bits_and_bad_elements(self):
        for name in NAMES:
            scalar, batch = getattr(em, name), getattr(em, name + "_batch")
            for length in (0, 1, 63, 64, 65, 200):
                source = array("d", (i % 16 / 16 for i in range(length)))
                output = array("d", [-7.0]) * length
                batch(memoryview(source).toreadonly(), output)
                expected = array("d", (scalar(x) for x in source))
                self.assertEqual(output.tobytes(), expected.tobytes())
                for bad in (math.nan, math.inf, 2.0) if length else ():
                    index = length // 2
                    saved = source[index]
                    source[index] = bad
                    with self.assertRaises(InvalidInputError) as raised:
                        batch(source, output)
                    self.assertEqual(raised.exception.index, index)
                    self.assertTrue(math.isnan(output[index]))
                    for i, x in enumerate(source):
                        if i != index:
                            self.assertEqual(
                                struct.pack("d", output[i]), struct.pack("d", scalar(x))
                            )
                    source[index] = saved

    def test_lengths_buffers_and_aliases(self):
        for name in NAMES:
            scalar, batch = getattr(em, name), getattr(em, name + "_batch")
            for n, m in ((0, 1), (1, 0), (63, 64), (65, 64), (200, 201)):
                output = array("d", [-7.0]) * m
                with self.assertRaises(ValueError):
                    batch(array("d", [0.25]) * n, output)
                self.assertEqual(output.tolist(), [-7.0] * m)
            for bad in (array("f", [0.25]), [0.25], b"bad"):
                with self.assertRaises(TypeError):
                    batch(bad, array("d", [0.0]))
            with self.assertRaises(TypeError):
                batch(array("d", [0.25]), memoryview(array("d", [0.0])).toreadonly())
            source = array("d", [0.0, -7.0, 0.25, -7.0, 0.5, -7.0])
            expected = array("d", (scalar(x) for x in source[::2]))
            batch(memoryview(source)[::2], memoryview(source)[::2])
            self.assertEqual(source[::2].tobytes(), expected.tobytes())
            self.assertEqual(source[1::2].tolist(), [-7.0] * 3)
            output = array("d", [0.0]) * 4
            with self.assertRaises(InvalidInputError) as raised:
                batch(array("d", [0.25, math.nan, 2.0, 0.5]), output)
            self.assertEqual(raised.exception.index, 1)
            self.assertTrue(math.isnan(output[1]) and math.isnan(output[2]))
            self.assertEqual(output[3], scalar(0.5))


if __name__ == "__main__":
    unittest.main()
