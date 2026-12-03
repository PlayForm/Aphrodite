"""Offline orientation only. No Hermes, IO, shell, network, or production authority."""

from dataclasses import dataclass
from enum import Enum
from hashlib import sha256


class Audience(Enum):
    MODEL = "model"
    PROGRAM = "program"
    INTERNAL = "internal"
    UNKNOWN = "unknown"


class Delivery(Enum):
    FULL = "full"
    ACK = "ack"
    REFERENCE = "reference"


@dataclass(frozen=True)
class Facts:
    audience: Audience
    scope: str | None
    native: str
    outcome: str
    exact: bool = True
    warning: bool = False
    requested_data: bool = False
    known_contract: bool = False
    receipt: str | None = None
    force_full: bool = False


@dataclass(frozen=True)
class Observation:
    delivery: Delivery
    text: str


class MemoryStore:
    """Toy in-memory scope binding. No durability, expiry, auth, or real redaction."""

    def __init__(self):
        self.blobs = {}
        self.refs = {}
        self.fail = False

    def put(self, scope: str, sanitized: bytes) -> str:
        if self.fail or not scope:
            raise OSError("store unavailable")
        digest = sha256(sanitized).hexdigest()
        self.blobs.setdefault(digest, sanitized)
        if self.blobs[digest] != sanitized:
            raise OSError("digest mismatch")
        # Toy deterministic ID; real handle must be opaque and authority-bound.
        ref = sha256((scope + ":" + digest).encode()).hexdigest()
        self.refs[(scope, ref)] = digest
        return ref

    def get(self, scope: str, ref: str) -> bytes | None:
        digest = self.refs.get((scope, ref))
        return self.blobs.get(digest) if digest is not None else None

    def delete(self, scope: str, ref: str) -> None:
        digest = self.refs.pop((scope, ref), None)
        if digest is not None and digest not in self.refs.values():
            self.blobs.pop(digest, None)


def select(facts: Facts) -> Observation:
    """Conservative receipt-only selector. Facts must come from verified host metadata."""
    full = Observation(Delivery.FULL, facts.native)
    if facts.audience is not Audience.MODEL or not facts.scope:
        return full
    if facts.force_full or not facts.known_contract or not facts.exact:
        return full
    if facts.outcome != "success" or facts.warning or facts.requested_data:
        return full
    if facts.receipt is None:
        return full
    return Observation(Delivery.ACK, facts.receipt)


def reference_example(store: MemoryStore, scope: str, sanitized: str) -> Observation:
    """Demonstrate store-before-reference, not a production durable issuance policy.

    Only called with synthetic sanitized input and trusted toy scope. In production,
    a memory insertion cannot prove recoverability across restart or eviction.
    """
    try:
        ref = store.put(scope, sanitized.encode())
        if store.get(scope, ref) != sanitized.encode():
            raise OSError("readback mismatch")
    except OSError:
        return Observation(Delivery.FULL, sanitized)
    return Observation(Delivery.REFERENCE, "fixture-ref:" + ref)
