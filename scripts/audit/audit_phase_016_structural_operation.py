"""Phase 016 prospective structural operation regression audit."""

import csv
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]

CRATE = ROOT / "crates/fme-authority"

CONFORMANCE = (
    ROOT / "conformance/structural-operation-v1"
)


def require(condition, message):
    if not condition:
        raise SystemExit(
            f"Phase 016: {message}: FAIL"
        )


source = (
    CRATE / "src/structural_operation_v1.rs"
).read_text()

lib = (
    CRATE / "src/lib.rs"
).read_text()

tests = (
    CRATE / "tests/structural_operation_v1.rs"
).read_text()

spec = (
    CONFORMANCE / "STRUCTURAL_OPERATION_V1.md"
).read_text()

manifest = tomllib.loads(
    (CRATE / "Cargo.toml").read_text()
)

profile = "FME-STRUCTURAL-OPERATION-V1"

require(
    profile in source and profile in spec,
    "structural operation profile binding",
)

require(
    "pub mod structural_operation_v1;" in lib,
    "production module export",
)

for export in (
    "StructuralOperationV1",
    "StructuralOperationErrorV1",
    "STRUCTURAL_OPERATION_MAGIC",
    "STRUCTURAL_OPERATION_PROFILE_ID",
    "STRUCTURAL_OPERATION_WIRE_VERSION",
    "encode_structural_operation",
):
    require(
        export in lib,
        f"public API export: {export}",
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

print(
    "Phase 016: profile and dependency boundary: PASS"
)

require(
    '*b"FMEO"' in source,
    "canonical FMEO magic",
)

require(
    "STRUCTURAL_OPERATION_WIRE_VERSION: u8 = 1"
    in source,
    "canonical wire version",
)

require(
    "PRIMARY_TRUNK_MATERIALIZATION: u8 = 1"
    in source,
    "supported operation discriminator",
)

require(
    "encode_authority_identity_material" in source,
    "sealed identity encoder reuse",
)

require(
    "to_be_bytes()" in source,
    "canonical big-endian length encoding",
)

for prohibited in (
    "digest_preimage(",
    "encode_preimage(",
    "derive_authority_identity(",
    "use sha2",
    "unsafe {",
    "pub fn decode_structural_operation",
):
    require(
        prohibited not in source,
        f"prohibited production mechanism: {prohibited}",
    )

print(
    "Phase 016: canonical and cryptographic boundary: PASS"
)

require(
    "material: PrimaryTrunkIdentityMaterialV1,"
    in source,
    "typed identity material retention",
)

require(
    "pub material:" not in source,
    "private operation material",
)

require(
    source.count("```compile_fail,") == 2,
    "compile-fail coverage inventory",
)

require(
    "pub fn primary_trunk_materialization" in source,
    "bounded operation constructor",
)

print(
    "Phase 016: prospective operation encapsulation: PASS"
)

for invariant in (
    "Prospective structural operation != accepted structural transition",
    "Canonical operation bytes != authorization evidence",
    "Canonical operation encoding != operational materialization",
    "Operation equality != duplicate operational materialization",
    "Declared HashHelix Profile != validated HashHelix Profile",
    "Historical identity != mutable configuration",
    "Structural operation representation != accepted history",
):
    require(invariant in spec, invariant)

print(
    "Phase 016: architectural invariant inventory: PASS"
)

fixture = (
    CONFORMANCE / "structural-operation-v1.tsv"
)

with fixture.open(
    encoding="utf-8", newline=""
) as stream:
    reader = csv.DictReader(
        stream, delimiter="\t"
    )

    require(
        reader.fieldnames == [
            "id",
            "kind",
            "root_vector_id",
            "namespace_hex",
            "root_seed_hex",
            "root_suite",
            "root_digest_hex",
            "declaration_hex",
            "hashhelix_profile_hex",
            "path",
            "topology_hex",
            "identity_suite",
            "identity_payload_hex",
            "operation_hex",
            "expected_error",
        ],
        "canonical fixture schema",
    )

    rows = list(reader)

positive = [
    row for row in rows
    if row["kind"] == "success"
]

negative = [
    row for row in rows
    if row["kind"] == "failure"
]

require(len(rows) == 37, "37-record inventory")
require(len(positive) == 30, "30 positive vectors")
require(len(negative) == 7, "7 inherited negative cases")

require(
    len({row["id"] for row in rows}) == 37,
    "unique vector identifiers",
)

require(
    len({
        row["operation_hex"]
        for row in positive
    }) == 30,
    "distinct canonical operation encodings",
)

require(
    {
        (
            row["root_suite"],
            row["identity_suite"],
        )
        for row in positive
    }
    == {
        ("SHA2-256", "SHA2-256"),
        ("SHA2-256", "SHA2-512"),
        ("SHA2-512", "SHA2-256"),
        ("SHA2-512", "SHA2-512"),
    },
    "complete historical and identity suite combinations",
)


def lp(value):
    return len(value).to_bytes(8, "big") + value


for row in positive:
    payload = bytes.fromhex(
        row["identity_payload_hex"]
    )

    operation = bytes.fromhex(
        row["operation_hex"]
    )

    require(
        payload.startswith(b"FMEI\x01"),
        f'{row["id"]}: sealed identity framing',
    )

    expected = (
        b"FMEO\x01"
        + lp(profile.encode("ascii"))
        + b"\x01"
        + lp(payload)
    )

    require(
        operation == expected,
        f'{row["id"]}: exact FMEO framing',
    )

    require(
        row["expected_error"] == "-",
        f'{row["id"]}: positive error sentinel',
    )

for row in negative:
    require(
        row["expected_error"] in {
            "EmptyHashHelixProfile",
            "InvalidHashHelixProfile",
        },
        f'{row["id"]}: inherited rejection class',
    )

    require(
        row["identity_payload_hex"] == "-"
        and row["operation_hex"] == "-",
        f'{row["id"]}: no rejected operation output',
    )

require(
    all(
        not line.endswith((b"\t", b" "))
        for line in fixture.read_bytes().splitlines()
    ),
    "fixture trailing whitespace prohibition",
)

require(
    tests.count("#[test]") >= 11,
    "minimum integration test coverage",
)

require(
    "structural-operation-v1.tsv" in tests,
    "Rust normative fixture consumption",
)

require(
    "reference_vectors_match_exact_structural_operation_bytes"
    in tests,
    "exact canonical byte comparison coverage",
)

print(
    "Phase 016: 30 positive / 7 inherited negative: PASS"
)

print(
    "Phase 016: exact operation framing: PASS"
)

print(
    "Phase 016: historical and identity suite coverage: PASS"
)

subprocess.run(
    [
        sys.executable,
        str(
            ROOT / "scripts/conformance"
            / "generate_structural_operation_v1.py"
        ),
        "--check",
    ],
    check=True,
)

print(
    "Phase 016 structural operation regression audit: PASS"
)
