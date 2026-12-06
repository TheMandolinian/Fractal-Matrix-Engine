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

CASES = {
    "baseline_absent": (b"example-system", None),
    "baseline_seed_a": (b"example-system", bytes.fromhex("000102ff")),
    "alternate_namespace": (b"alternate-system", None),
    "baseline_seed_b": (b"example-system", bytes.fromhex("000102fe")),
    "binary_namespace": (bytes.fromhex("00ff8041"), bytes.fromhex("000102ff")),
}


def require(condition, message):
    if not condition:
        raise SystemExit(f"Phase 011 audit: FAIL - {message}")


def lp(value):
    return len(value).to_bytes(8, "big") + value


def read_json(path):
    return json.loads((ROOT / path).read_text())


fixture = read_json(
    "conformance/sra-identity-v1/sra-identity-v1.json"
)

require(fixture["profile_id"] == PROFILE, "identity profile")
require(fixture["fixture_format_version"] == 1, "fixture version")
require(fixture["provenance"]["phase"] == "011", "phase")
require(
    fixture["provenance"]["independent_reproduction"] is False,
    "incorrect reproduction claim",
)

expected = {
    f"{case}_{suite.lower()}": (namespace, seed, suite)
    for case, (namespace, seed) in CASES.items()
    for suite in SUITES
}

vectors = fixture["identity_vectors"]
require(len(vectors) == 10, "vector count")

seen = set()
digests = set()

for v in vectors:
    ident = v["id"]

    require(ident in expected, f"unexpected vector {ident}")
    require(ident not in seen, f"duplicate vector {ident}")
    seen.add(ident)

    namespace, seed, suite = expected[ident]

    require(v["namespace_hex"] == namespace.hex(), ident)
    require(
        v["root_seed_hex"] == (None if seed is None else seed.hex()),
        ident,
    )
    require(v["hash_suite_identifier"] == suite, ident)

    canonical = (
        b"FMES\x01"
        + lp(b"FME-SRA-CANONICAL-V1")
        + b"\x01"
        + lp(namespace)
        + lp(b"FME-FER-AFFINE-2D-BINARY-V1")
        + lp(suite.encode("ascii"))
        + (b"\x00" if seed is None else b"\x01" + lp(seed))
    )

    preimage = b"FMEP\x01" + lp(DOMAIN) + lp(canonical)
    digest = SUITES[suite](preimage).hexdigest()

    require(v["canonical_sra_hex"] == canonical.hex(), ident)
    require(v["preimage_hex"] == preimage.hex(), ident)
    require(v["commitment_digest_hex"] == digest, ident)

    require(v["identity"] == {
        "profile_id": PROFILE,
        "commitment_profile_id": COMMITMENT,
        "domain_identifier": DOMAIN.decode("ascii"),
        "hash_suite_identifier": suite,
        "digest_hex": digest,
    }, f"typed identity mismatch: {ident}")

    require((suite, digest) not in digests, f"fixture collision: {ident}")
    digests.add((suite, digest))

require(seen == set(expected), "incomplete vector coverage")

print("Phase 011: exact 10-vector coverage: PASS")
print("Phase 011: secondary Python reproduction: PASS")

prior = read_json(
    "conformance/sra-commitment-v1/sra-commitment-v1.json"
)

for old in prior["commitment_vectors"]:
    matches = [
        v for v in vectors
        if v["canonical_sra_hex"] == old["canonical_sra_hex"]
    ]

    require(len(matches) == 1, "historical vector coverage")
    require(
        matches[0]["preimage_hex"] == old["preimage_hex"],
        "historical preimage mismatch",
    )
    require(
        matches[0]["commitment_digest_hex"] == old["digest_hex"],
        "historical commitment mismatch",
    )

print("Phase 011: Phase 010 commitment compatibility: PASS")

rust = (ROOT / "crates/fme-sra/src/identity_v1.rs").read_text()

for token in (
    PROFILE,
    "pub struct StableSraIdentityV1",
    "pub fn derive_sra_identity",
    "commitment: SraCommitmentV1",
    "commit_sra(artifact)?",
):
    require(token in rust, f"missing implementation token: {token}")

for token in (
    "sha2::",
    "Sha256::",
    "Sha512::",
    "encode_sra(",
    "encode_preimage(",
    "digest_preimage(",
):
    require(token not in rust, f"duplicate cryptographic path: {token}")

print("Phase 011: implementation boundary inspection: PASS")
print("Phase 011 SRA stable identity audit: PASS")
