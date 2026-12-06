#!/usr/bin/env python3

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

PROFILE = "FME-SRA-STABLE-IDENTITY-V1"
COMMITMENT = "FME-SRA-COMMITMENT-V1"
DOMAIN = b"FME/SINGULARITY/V1"

SUITES = {
    "SHA2-256": hashlib.sha256,
    "SHA2-512": hashlib.sha512,
}

CASES = [
    ("baseline_absent", b"example-system", None),
    ("baseline_seed_a", b"example-system", bytes.fromhex("000102ff")),
    ("alternate_namespace", b"alternate-system", None),
    ("baseline_seed_b", b"example-system", bytes.fromhex("000102fe")),
    ("binary_namespace", bytes.fromhex("00ff8041"), bytes.fromhex("000102ff")),
]


def lp(value):
    return len(value).to_bytes(8, "big") + value


def encode_sra(namespace, suite, seed):
    return (
        b"FMES\x01"
        + lp(b"FME-SRA-CANONICAL-V1")
        + b"\x01"
        + lp(namespace)
        + lp(b"FME-FER-AFFINE-2D-BINARY-V1")
        + lp(suite.encode("ascii"))
        + (b"\x00" if seed is None else b"\x01" + lp(seed))
    )


vectors = []

for case_id, namespace, seed in CASES:
    for suite, digest_fn in SUITES.items():
        canonical = encode_sra(namespace, suite, seed)
        preimage = b"FMEP\x01" + lp(DOMAIN) + lp(canonical)
        digest = digest_fn(preimage).hexdigest()

        vectors.append({
            "id": f"{case_id}_{suite.lower()}",
            "namespace_hex": namespace.hex(),
            "root_seed_hex": None if seed is None else seed.hex(),
            "hash_suite_identifier": suite,
            "canonical_sra_hex": canonical.hex(),
            "preimage_hex": preimage.hex(),
            "commitment_digest_hex": digest,
            "identity": {
                "profile_id": PROFILE,
                "commitment_profile_id": COMMITMENT,
                "domain_identifier": DOMAIN.decode("ascii"),
                "hash_suite_identifier": suite,
                "digest_hex": digest,
            },
        })

assert len(vectors) == 10
assert len({v["id"] for v in vectors}) == 10

fixture = {
    "fixture_format_version": 1,
    "profile_id": PROFILE,
    "provenance": {
        "phase": "011",
        "reference_method": "secondary-python-sra-preimage-hashlib",
        "reference_script": "scripts/conformance/generate_sra_identity_v1.py",
        "independent_reproduction": False,
    },
    "identity_vectors": vectors,
}

target = ROOT / "conformance/sra-identity-v1/sra-identity-v1.json"
target.write_text(json.dumps(fixture, indent=2) + "\n")

print(f"Generated: {target.relative_to(ROOT)}")
print(f"Identity vectors: {len(vectors)}")
print("Unique vector identifiers: PASS")
