"""Phase 015 Authority Stable Identity regression audit."""

import csv
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "crates/fme-authority"
CONFORMANCE = ROOT / "conformance/authority-identity-v1"


def require(condition, message):
    if not condition:
        raise SystemExit(f"Phase 015: {message}: FAIL")


source = (CRATE / "src/authority_identity_v1.rs").read_text()
lib = (CRATE / "src/lib.rs").read_text()
tests = (CRATE / "tests/authority_identity_v1.rs").read_text()
spec = (CONFORMANCE / "AUTHORITY_IDENTITY_V1.md").read_text()

manifest = tomllib.loads(
    (CRATE / "Cargo.toml").read_text()
)

profile = "FME-AUTHORITY-STABLE-IDENTITY-V1"

require(
    profile in source and profile in spec,
    "identity profile binding",
)

require(
    "pub mod authority_identity_v1;" in lib,
    "production module export",
)

require(
    manifest["dependencies"] == {
        "fme-sra": {"path": "../fme-sra"},
        "fme-fer": {"path": "../fme-fer"},
        "fme-crypto": {"path": "../fme-crypto"},
    },
    "exact production dependency boundary",
)

require(
    manifest.get("dev-dependencies", {}) == {},
    "exact test dependency boundary",
)

print("Phase 015: profile and dependency boundary: PASS")

for primitive in (
    "encode_topology_address",
    "encode_preimage",
    "digest_preimage",
    "DomainId::AuthorityDomainV1",
    "DigestValue",
):
    require(
        primitive in source,
        f"sealed primitive reuse: {primitive}",
    )

for prohibited in (
    "use sha2",
    "Sha256::digest",
    "Sha512::digest",
    "unsafe {",
):
    require(
        prohibited not in source,
        f"prohibited duplicate mechanism: {prohibited}",
    )

require(
    '*b"FMEI"' in source,
    "identity payload framing",
)

print("Phase 015: canonical and cryptographic composition: PASS")

for field in (
    "declaration",
    "hashhelix_profile_id",
    "topology",
    "identity_suite",
    "digest",
):
    require(
        f"pub {field}:" not in source,
        f"private identity-bearing field: {field}",
    )

require(
    source.count("```compile_fail,") == 2,
    "compile-fail coverage inventory",
)

require(
    "ProspectiveAuthorityIdentityV1" in source,
    "prospective identity boundary",
)

print("Phase 015: identity encapsulation: PASS")

for invariant in (
    "Prospective identity != accepted structural authority",
    "Identity derivation != operational materialization",
    "Stable SRA Identity != Stable Authority Identity",
    "Topology descriptor != Stable Authority Identity",
    "Coordinate equality != authority identity equality",
    "Canonical identity encoding != declaration authorization",
    "Declared HashHelix Profile != validated HashHelix Profile",
    "Historical identity != mutable configuration",
    "Stable Authority Identity != Authority Domain Commitment",
):
    require(invariant in spec, invariant)

print("Phase 015: architectural invariant inventory: PASS")

fixture = CONFORMANCE / "authority-identity-v1.tsv"

with fixture.open(encoding="utf-8", newline="") as stream:
    rows = list(csv.DictReader(stream, delimiter="\t"))

positive = [row for row in rows if row["kind"] == "success"]
negative = [row for row in rows if row["kind"] == "failure"]

require(len(rows) == 37, "37-vector inventory")
require(len(positive) == 30, "30 positive vectors")
require(len(negative) == 7, "7 negative vectors")

require(
    len({row["id"] for row in rows}) == 37,
    "unique vector identifiers",
)

require(
    len({row["payload_hex"] for row in positive}) == 30,
    "distinct canonical payloads",
)

require(
    len({
        (row["identity_suite"], row["identity_digest_hex"])
        for row in positive
    }) == 30,
    "distinct typed identity vectors",
)

suite_pairs = {
    (row["root_suite"], row["identity_suite"])
    for row in positive
}

require(
    suite_pairs == {
        ("SHA2-256", "SHA2-256"),
        ("SHA2-256", "SHA2-512"),
        ("SHA2-512", "SHA2-256"),
        ("SHA2-512", "SHA2-512"),
    },
    "complete historical and identity suite combinations",
)

for row in negative:
    require(
        row["expected_error"] in {
            "EmptyHashHelixProfile",
            "InvalidHashHelixProfile",
        },
        f'{row["id"]}: deterministic rejection class',
    )

    require(
        not row["payload_hex"]
        and not row["preimage_hex"]
        and not row["identity_digest_hex"],
        f'{row["id"]}: no rejected identity output',
    )

require(
    tests.count("#[test]") >= 11,
    "minimum behavioral and conformance coverage",
)

require(
    "authority-identity-v1.tsv" in tests,
    "Rust normative fixture consumption",
)

print("Phase 015: 30 positive / 7 negative vectors: PASS")
print("Phase 015: historical and identity suite coverage: PASS")

subprocess.run(
    [
        sys.executable,
        str(
            ROOT
            / "scripts/conformance"
            / "generate_authority_identity_v1.py"
        ),
        "--check",
    ],
    check=True,
)

print("Phase 015 authority identity regression audit: PASS")
