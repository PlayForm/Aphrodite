"""Tests for the standalone toy model, not Hermes integration tests."""

import unittest
from dataclasses import replace

from reference_model import (
    Audience, Delivery, Facts, MemoryStore, reference_example, select,
)


class ReceiptTests(unittest.TestCase):
    def setUp(self):
        self.facts = Facts(
            audience=Audience.MODEL, scope="fixture-A", native='{"exit_code":0}',
            outcome="success", known_contract=True, receipt="OK | verified",
        )

    def test_verified_receipt(self):
        self.assertEqual(select(self.facts).delivery, Delivery.ACK)

    def test_preserve_native(self):
        for overrides in (
            {"audience": Audience.PROGRAM},
            {"audience": Audience.UNKNOWN},
            {"audience": Audience.INTERNAL},
            {"scope": None},
            {"outcome": "failure"},
            {"outcome": "pending"},
            {"outcome": "partial"},
            {"outcome": "cancelled"},
            {"warning": True},
            {"exact": False},
            {"requested_data": True},
            {"force_full": True},
            {"known_contract": False},
            {"receipt": None},
        ):
            with self.subTest(overrides=overrides):
                result = select(replace(self.facts, **overrides))
                self.assertEqual(result.delivery, Delivery.FULL)
                self.assertEqual(result.text, self.facts.native)


class ReferenceTests(unittest.TestCase):
    def test_store_failure(self):
        store = MemoryStore()
        store.fail = True
        result = reference_example(store, "fixture-A", "sanitized")
        self.assertEqual(result.delivery, Delivery.FULL)
        self.assertEqual(result.text, "sanitized")

    def test_scope_and_dedup(self):
        store = MemoryStore()
        a = store.put("fixture-A", b"same")
        b = store.put("fixture-B", b"same")
        self.assertNotEqual(a, b)
        self.assertEqual(len(store.blobs), 1)
        self.assertIsNone(store.get("fixture-B", a))
        self.assertEqual(store.get("fixture-A", a), b"same")
        self.assertEqual(store.get("fixture-B", b), b"same")
        store.delete("fixture-A", a)
        self.assertIsNone(store.get("fixture-A", a))
        self.assertEqual(store.get("fixture-B", b), b"same")
        store.delete("fixture-B", b)
        self.assertEqual(store.blobs, {})

    def test_immutable_bytes(self):
        store = MemoryStore()
        ref = store.put("fixture-A", b"original")
        other = store.put("fixture-A", b"expanded")
        self.assertNotEqual(ref, other)
        self.assertEqual(store.get("fixture-A", ref), b"original")

    def test_reference_readback(self):
        store = MemoryStore()
        result = reference_example(store, "fixture-A", "sanitized")
        self.assertEqual(result.delivery, Delivery.REFERENCE)
        ref = result.text.removeprefix("fixture-ref:")
        self.assertEqual(store.get("fixture-A", ref), b"sanitized")


if __name__ == "__main__":
    unittest.main()
