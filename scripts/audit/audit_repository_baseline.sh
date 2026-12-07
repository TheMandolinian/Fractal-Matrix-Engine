#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

fail() {
    printf 'repository baseline audit: FAIL: %s\n' "$1" >&2
    exit 1
}

required_files=(
    "Cargo.toml"
    "Cargo.lock"
    "rust-toolchain.toml"
    "README.md"
    "LICENSE"
    "CONTRIBUTING.md"
    "SECURITY.md"
    "CHANGELOG.md"
    ".github/workflows/ci.yml"
    "scripts/audit/audit_repository_baseline.sh"
    "scripts/audit/audit_phase_004_conformance_expansion.py"
    "scripts/audit/audit_phase_005_benchmark_characterization.py"
    "scripts/audit/audit_phase_006_baseline_fer_canonical_encoding.py"
    "scripts/audit/audit_phase_007_cryptographic_registry_preimage.py"
    "scripts/audit/audit_phase_008_registered_sha2_digest.py"
    "scripts/audit/audit_phase_009_sra_canonical_serialization.py"
    "scripts/audit/audit_phase_010_sra_commitment_profile.py"
    "scripts/audit/audit_phase_011_sra_stable_identity.py"
    "scripts/audit/audit_phase_012_authority_materialization.py"
    "scripts/audit/audit_phase_013_primary_trunk.py"
    "crates/fme-authority/tests/topology_address_v1.rs"
    "scripts/conformance/generate_topology_address_v1.py"
    "conformance/topology-address-v1/TOPOLOGY_ADDRESS_V1.md"
    "scripts/audit/audit_phase_014_topology_address.py"
    "scripts/audit/audit_phase_015_authority_identity.py"
    "scripts/audit/audit_phase_016_structural_operation.py"
    "scripts/conformance/generate_structural_operation_v1.py"
    "crates/fme-authority/src/structural_operation_v1.rs"
    "crates/fme-authority/tests/structural_operation_v1.rs"
    "conformance/structural-operation-v1/STRUCTURAL_OPERATION_V1.md"
    "conformance/structural-operation-v1/structural-operation-v1.tsv"
    "scripts/conformance/generate_authority_identity_v1.py"
    "crates/fme-authority/src/authority_identity_v1.rs"
    "crates/fme-authority/tests/authority_identity_v1.rs"
    "conformance/authority-identity-v1/AUTHORITY_IDENTITY_V1.md"
    "conformance/authority-identity-v1/authority-identity-v1.tsv"
    "crates/fme-authority/src/topology_address_v1.rs"
    "conformance/topology-address-v1/topology-address-v1.tsv"
    "crates/fme-authority/src/primary_trunk_v1.rs"
    "crates/fme-authority/tests/primary_trunk_v1.rs"
    "conformance/primary-trunk-declaration-v1/PRIMARY_TRUNK_DECLARATION_V1.md"
    "conformance/authority-materialization-v1/AUTHORITY_MATERIALIZATION_V1.md"
    "crates/fme-authority/Cargo.toml"
    "crates/fme-authority/src/lib.rs"
    "crates/fme-authority/src/materialization_v1.rs"
    "crates/fme-authority/tests/materialization_v1.rs"
    "scripts/conformance/generate_sra_identity_v1.py"
    "conformance/sra-identity-v1/SRA_IDENTITY_V1.md"
    "conformance/sra-identity-v1/sra-identity-v1.json"
    "crates/fme-sra/src/identity_v1.rs"
    "crates/fme-sra/tests/identity_v1.rs"
    "crates/fme-sra/tests/identity_conformance_v1.rs"
    "scripts/conformance/generate_crypto_registry_v1.py"
    "scripts/conformance/generate_crypto_digest_v1.py"
    "scripts/conformance/generate_sra_canonical_v1.py"
    "scripts/conformance/generate_sra_commitment_v1.py"
    "conformance/sra-canonical-v1/CANONICAL_WIRE_V1.md"
    "conformance/sra-canonical-v1/sra-canonical-v1.json"
    "conformance/sra-commitment-v1/SRA_COMMITMENT_V1.md"
    "conformance/sra-commitment-v1/sra-commitment-v1.json"
    "crates/fme-sra/Cargo.toml"
    "crates/fme-sra/src/lib.rs"
    "crates/fme-sra/src/error.rs"
    "crates/fme-sra/src/sra_v1.rs"
    "crates/fme-sra/src/commitment_v1.rs"
    "crates/fme-sra/tests/canonical_v1.rs"
    "crates/fme-sra/tests/conformance_v1.rs"
    "crates/fme-sra/tests/commitment_v1.rs"
    "crates/fme-sra/tests/commitment_conformance_v1.rs"
    "conformance/crypto-registry-v1/CRYPTO_REGISTRY_V1.md"
    "conformance/crypto-registry-v1/crypto-registry-v1.json"
    "conformance/crypto-digest-v1/CRYPTO_DIGEST_V1.md"
    "conformance/crypto-digest-v1/crypto-digest-v1.json"
    "crates/fme-crypto/src/digest_v1.rs"
    "crates/fme-crypto/tests/digest_v1.rs"
    "crates/fme-crypto/Cargo.toml"
    "crates/fme-crypto/src/lib.rs"
    "crates/fme-crypto/tests/registry_preimage_v1.rs"
    "crates/fme-fer/benches/baseline_v1.rs"
    "docs/IMPLEMENTATION_SCOPE.md"
    "docs/PROFILE_STATUS.md"
    "docs/MATURITY_MODEL.md"
    "docs/CONFORMANCE_POLICY.md"
    "docs/DEVELOPMENT_GUARDRAILS.md"
    "docs/phase-docs/README.md"
    "docs/phase-docs/phase-001-100/index.md"
    "docs/phase-docs/phase-001-100/phase 001/closeout.md"
    "docs/phase-docs/phase-001-100/phase 002/closeout.md"
    "docs/phase-docs/phase-001-100/phase 003/closeout.md"
    "docs/phase-docs/phase-001-100/phase 004/closeout.md"
    "docs/phase-docs/phase-001-100/phase 005/closeout.md"
    "docs/phase-docs/phase-001-100/phase 006/closeout.md"
    "docs/phase-docs/phase-001-100/phase 007/closeout.md"
    "docs/phase-docs/phase-001-100/phase 008/closeout.md"
    "docs/phase-docs/phase-001-100/phase 009/closeout.md"
    "docs/phase-docs/phase-001-100/phase 010/closeout.md"
    "docs/phase-docs/phase-001-100/phase 011/closeout.md"
    "docs/phase-docs/phase-001-100/phase 012/closeout.md"
    "docs/phase-docs/phase-001-100/phase 013/closeout.md"
    "docs/phase-docs/phase-001-100/phase 014/closeout.md"
    "docs/phase-docs/phase-001-100/phase 015/closeout.md"
    "docs/phase-docs/phase-001-100/phase 016/closeout.md"
    "conformance/fer-affine-2d-binary-v1/vectors.json"
    "scripts/conformance/reference_fer_affine_2d_binary_v1.py"
)

for file in "${required_files[@]}"; do
    [[ -f "$file" ]] || fail "missing required file: $file"
done

grep -Fq 'channel = "1.98.1"' rust-toolchain.toml \
    || fail "Rust toolchain is not pinned to 1.98.1"

grep -Fq 'license = "Apache-2.0"' Cargo.toml \
    || fail "Apache-2.0 workspace license declaration missing"

grep -Fq '#![forbid(unsafe_code)]' crates/fme-fer/src/lib.rs \
    || fail "fme-fer unsafe-code prohibition missing"

grep -Fq 'FME-FER-AFFINE-2D-BINARY-V1' \
    conformance/fer-affine-2d-binary-v1/vectors.json \
    || fail "baseline FER profile binding missing"

phase_index="docs/phase-docs/phase-001-100/index.md"
phase_001="docs/phase-docs/phase-001-100/phase 001/closeout.md"
phase_002="docs/phase-docs/phase-001-100/phase 002/closeout.md"
phase_003="docs/phase-docs/phase-001-100/phase 003/closeout.md"
phase_004="docs/phase-docs/phase-001-100/phase 004/closeout.md"
phase_005="docs/phase-docs/phase-001-100/phase 005/closeout.md"
phase_006="docs/phase-docs/phase-001-100/phase 006/closeout.md"
phase_007="docs/phase-docs/phase-001-100/phase 007/closeout.md"
phase_008="docs/phase-docs/phase-001-100/phase 008/closeout.md"
phase_009="docs/phase-docs/phase-001-100/phase 009/closeout.md"
phase_010="docs/phase-docs/phase-001-100/phase 010/closeout.md"
phase_011="docs/phase-docs/phase-001-100/phase 011/closeout.md"
phase_012="docs/phase-docs/phase-001-100/phase 012/closeout.md"

grep -Fq '| Phase | Scope | Status | Implementation Anchor | Documentation Anchor | Anchor Repair |' "$phase_index" \
    || fail "lifecycle-anchor phase ledger header missing"

grep -Fq '| 001 | Exact Baseline FER Core | SEALED | `cb7861b9` | `aa7aaa84` |' "$phase_index" \
    || fail "Phase 001 dual-anchor index entry is incorrect"

grep -Fq '| 002 | External Conformance Vector Consumption | SEALED | `c5e996b5` | `aa7aaa84` |' "$phase_index" \
    || fail "Phase 002 dual-anchor index entry is incorrect"

grep -Fq '| 003 | Institutional Repository Baseline | SEALED | `aa7aaa84` | `dc359eed` |' "$phase_index" \
    || fail "Phase 003 dual-anchor index entry is incorrect"

grep -Fq '| 004 | Baseline FER Conformance Expansion | SEALED | `b417d542` | `b0ad7139` |' "$phase_index" \
    || fail "Phase 004 dual-anchor index entry is incorrect"

grep -Fq '| 005 | Baseline FER Benchmark Characterization | SEALED | `f3ab055b` | `80f66946` |' "$phase_index" \
    || fail "Phase 005 dual-anchor index entry is incorrect"

grep -Fq '| 006 | Baseline FER Canonical Encoding | SEALED | `7322debe` | `c45746aa` | `cd289812` |' "$phase_index" \
    || fail "Phase 006 lifecycle-anchor index entry is incorrect"

for phase_file in \
    "$phase_001" \
    "$phase_002" \
    "$phase_003" \
    "$phase_004" \
    "$phase_005" \
    "$phase_006"
do
    grep -Fq 'Status: **SEALED**' "$phase_file" \
        || fail "sealed phase closeout status missing: $phase_file"
done

grep -Fq '`cb7861b9`' "$phase_001" \
    || fail "Phase 001 implementation anchor is incorrect"

grep -Fq '`c5e996b5`' "$phase_002" \
    || fail "Phase 002 implementation anchor is incorrect"

grep -Fq '`aa7aaa84`' "$phase_003" \
    || fail "Phase 003 implementation anchor is incorrect"

grep -Fq '`b417d54`' "$phase_004" \
    || fail "Phase 004 implementation anchor is incorrect"

grep -Fq '`f3ab055`' "$phase_005" \
    || fail "Phase 005 implementation anchor is incorrect"

grep -Fq '`7322debe`' "$phase_006" \
    || fail "Phase 006 implementation merge anchor is incorrect"

grep -Fq '`c45746aa`' "$phase_006" \
    || fail "Phase 006 documentation merge anchor is incorrect"

grep -Fq '`cd289812`' "$phase_006" \
    || fail "Phase 006 anchor-repair merge is incorrect"

grep -Fq '| 007 | Baseline Cryptographic Registry and Preimage Contract | SEALED | `a237660a` | `8d49bf9e` | `749fcd7f` |' "$phase_index" \
    || fail "Phase 007 sealed ledger entry is incorrect"

grep -Fq 'Status: **SEALED**' "$phase_007" \
    || fail "Phase 007 closeout status is not SEALED"

grep -Fq '`a237660a`' "$phase_007" \
    || fail "Phase 007 implementation merge anchor is incorrect"

grep -Fq '`8d49bf9e`' "$phase_007" \
    || fail "Phase 007 documentation merge anchor is incorrect"

grep -Fq '`749fcd7f`' "$phase_007" \
    || fail "Phase 007 anchor-repair merge is incorrect"

grep -Fq '| 008 | Baseline Registered SHA-2 Digest Execution | SEALED | `443275a8` | `07130bf3` | `40b31897` |' "$phase_index" \
    || fail "Phase 008 sealed ledger entry is incorrect"

grep -Fq 'Status: **SEALED**' "$phase_008" \
    || fail "Phase 008 closeout status is not SEALED"

grep -Fq '`443275a8`' "$phase_008" \
    || fail "Phase 008 implementation merge anchor is incorrect"

grep -Fq '`07130bf3`' "$phase_008" \
    || fail "Phase 008 documentation merge anchor is incorrect"

grep -Fq '`40b31897`' "$phase_008" \
    || fail "Phase 008 anchor-repair merge is incorrect"

grep -Fq '| 009 | Baseline Singularity Root Artifact Canonical Serialization | SEALED | `ff1ca940` | `4dab2f5b` | `5b2b547` |' "$phase_index" \
    || fail "Phase 009 sealed ledger entry is incorrect"

grep -Fq 'Status: **SEALED**' "$phase_009" \
    || fail "Phase 009 closeout status is not SEALED"

grep -Fq '`ff1ca940`' "$phase_009" \
    || fail "Phase 009 implementation merge anchor is incorrect"

phase_009_documentation_anchor="$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_009")"
[[ "$phase_009_documentation_anchor" == '`4dab2f5b`' ]] \
    || fail "Phase 009 documentation merge anchor is incorrect"

phase_009_repair_anchor="$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_009")"
[[ "$phase_009_repair_anchor" == '`5b2b547`' ]] \
    || fail "Phase 009 anchor-repair merge is incorrect"

grep -Fq '| 010 | Baseline SRA Commitment Profile | SEALED | `96276106` | `ccd092d4` | `72017c56` |' "$phase_index" \
    || fail "Phase 010 sealed ledger entry is incorrect"

grep -Fq 'Status: **SEALED**' "$phase_010" \
    || fail "Phase 010 closeout status is not SEALED"

grep -Fq '`96276106`' "$phase_010" \
    || fail "Phase 010 implementation merge anchor is incorrect"

phase_010_documentation_anchor="$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_010")"
[[ "$phase_010_documentation_anchor" == '`ccd092d4`' ]] \
    || fail "Phase 010 documentation merge anchor is incorrect"

phase_010_repair_anchor="$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_010")"
[[ "$phase_010_repair_anchor" == '`72017c56`' ]] \
    || fail "Phase 010 anchor-repair merge is incorrect"

grep -Fq 'Last sealed phase: **015**' "$phase_index" \
    || fail "Phase 015 is not recorded as the last sealed phase"

grep -Fq '| 011 | SRA Stable Identity Derivation | SEALED | `e853dc9b` | `af953f60` | `7a0394cd` |' "$phase_index" \
    || fail "Phase 011 sealed ledger entry is incorrect"

grep -Fq 'Status: **SEALED**' "$phase_011" \
    || fail "Phase 011 closeout status is not SEALED"

grep -Fq '`e853dc9b`' "$phase_011" \
    || fail "Phase 011 implementation merge anchor is incorrect"

phase_011_documentation_anchor="$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_011")"
[[ "$phase_011_documentation_anchor" == '`af953f60`' ]] \
    || fail "Phase 011 documentation merge anchor is incorrect"

phase_011_repair_anchor="$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_011")"
[[ "$phase_011_repair_anchor" == '`7a0394cd`' ]] \
    || fail "Phase 011 anchor-repair merge is incorrect"

grep -Fxq 'Current phase: **016 — lifecycle documentation**' "$phase_index" \
    || fail "Phase 016 lifecycle position is incorrect"

grep -Fxq '| 012 | Authority Domain Materialization Boundary | SEALED | `52f12ae` | `ad0d55c` | `f296d85` |' "$phase_index" \
    || fail "Phase 012 sealed ledger entry is incorrect"

grep -Fxq 'Status: **SEALED**' "$phase_012" \
    || fail "Phase 012 closeout status is incorrect"

phase_012_implementation_anchor="$(awk '/^Implementation merge anchor:/{getline; getline; print; exit}' "$phase_012")"
[[ "$phase_012_implementation_anchor" == '`52f12ae`' ]] \
    || fail "Phase 012 implementation anchor is incorrect"

phase_012_documentation_anchor="$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_012")"
[[ "$phase_012_documentation_anchor" == '`ad0d55c`' ]] \
    || fail "Phase 012 documentation anchor is incorrect"

phase_012_repair_anchor="$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_012")"
[[ "$phase_012_repair_anchor" == '`f296d85`' ]] \
    || fail "Phase 012 repair anchor is incorrect"

phase_013="docs/phase-docs/phase-001-100/phase 013/closeout.md"

grep -Fxq '| 013 | Primary Trunk Declaration Contract | SEALED | `e4cdd25` | `0dc5825` | `20bc6ae` |' "$phase_index" \
    || fail "Phase 013 sealed ledger entry is incorrect"

grep -Fxq 'Status: **SEALED**' "$phase_013" \
    || fail "Phase 013 closeout status is incorrect"

[[ "$(awk '/^Implementation merge anchor:/{getline; getline; print; exit}' "$phase_013")" == '`e4cdd25`' ]] \
    || fail "Phase 013 Implementation merge anchor is incorrect"

[[ "$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_013")" == '`0dc5825`' ]] \
    || fail "Phase 013 Documentation merge anchor is incorrect"

[[ "$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_013")" == '`20bc6ae`' ]] \
    || fail "Phase 013 Anchor repair merge is incorrect"

phase_014="docs/phase-docs/phase-001-100/phase 014/closeout.md"

grep -Fxq '| 014 | Topology Address Descriptor Canonical Contract | SEALED | `77c4afd` | `3b60ef3` | `95e8a58` |' "$phase_index" \
    || fail "Phase 014 sealed ledger entry is incorrect"

grep -Fxq 'Status: **SEALED**' "$phase_014" \
    || fail "Phase 014 closeout status is incorrect"

[[ "$(awk '/^Implementation merge anchor:/{getline; getline; print; exit}' "$phase_014")" == '`77c4afd`' ]] \
    || fail "Phase 014 implementation anchor is incorrect"

[[ "$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_014")" == '`3b60ef3`' ]] \
    || fail "Phase 014 documentation anchor is incorrect"

[[ "$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_014")" == '`95e8a58`' ]] \
    || fail "Phase 014 anchor-repair merge is incorrect"

phase_015="docs/phase-docs/phase-001-100/phase 015/closeout.md"

grep -Fxq '| 015 | Stable Authority Domain Identity Derivation | SEALED | `7f8b054` | `1cafcb3` | `6c18af8` |' "$phase_index" \
    || fail "Phase 015 sealed ledger entry is incorrect"

grep -Fxq 'Status: **SEALED**' "$phase_015" \
    || fail "Phase 015 closeout status is incorrect"

[[ "$(awk '/^Implementation merge anchor:/{getline; getline; print; exit}' "$phase_015")" == '`7f8b054`' ]] \
    || fail "Phase 015 implementation anchor is incorrect"

[[ "$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_015")" == '`1cafcb3`' ]] \
    || fail "Phase 015 documentation anchor is incorrect"

[[ "$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_015")" == '`6c18af8`' ]] \
    || fail "Phase 015 anchor-repair merge is incorrect"

phase_016="docs/phase-docs/phase-001-100/phase 016/closeout.md"

grep -Fxq '| 016 | Canonical Prospective Structural Operation Contract | IMPLEMENTED | `bd61123` | `PENDING_AFTER_DOCUMENTATION_MERGE` | `PENDING_AFTER_ANCHOR_REPAIR_MERGE` |' "$phase_index" \
    || fail "Phase 016 implementation ledger entry is incorrect"

grep -Fxq 'Status: **IMPLEMENTED**' "$phase_016" \
    || fail "Phase 016 closeout status is incorrect"

[[ "$(awk '/^Implementation merge anchor:/{getline; getline; print; exit}' "$phase_016")" == '`bd61123`' ]] \
    || fail "Phase 016 implementation merge anchor is incorrect"

[[ "$(awk '/^Documentation merge anchor:/{getline; getline; print; exit}' "$phase_016")" == '`PENDING_AFTER_DOCUMENTATION_MERGE`' ]] \
    || fail "Phase 016 documentation marker is incorrect"

[[ "$(awk '/^Anchor repair merge:/{getline; getline; print; exit}' "$phase_016")" == '`PENDING_AFTER_ANCHOR_REPAIR_MERGE`' ]] \
    || fail "Phase 016 repair marker is incorrect"

# Temporary Phase 016 documentation lifecycle exception.
# Exactly four marker occurrences across two authorized files.

python3 - <<'PY_PENDING'
import re
from pathlib import Path

root = Path("docs/phase-docs/phase-001-100")

expected = {
    "index.md": [
        "PENDING_AFTER_DOCUMENTATION_MERGE",
        "PENDING_AFTER_ANCHOR_REPAIR_MERGE",
    ],
    "phase 016/closeout.md": [
        "PENDING_AFTER_DOCUMENTATION_MERGE",
        "PENDING_AFTER_ANCHOR_REPAIR_MERGE",
    ],
}

actual = {}

for path in root.rglob("*"):
    if not path.is_file():
        continue

    markers = re.findall(
        rb"PENDING_AFTER_[^\\s`|]*",
        path.read_bytes(),
    )

    if markers:
        actual[path.relative_to(root).as_posix()] = [
            marker.decode("ascii") for marker in markers
        ]

if actual != expected:
    raise SystemExit(
        f"Unexpected pending-anchor inventory: {actual}"
    )

print("Phase 016 exact four-marker lifecycle exception: PASS")
PY_PENDING

printf '%s\n' "repository baseline audit: lifecycle-anchor phase ledger semantics: PASS"

python3 - <<'PY'
import json
from pathlib import Path

path = Path("conformance/fer-affine-2d-binary-v1/vectors.json")
data = json.loads(path.read_text(encoding="utf-8"))

assert data["fixture_format_version"] == 2
assert data["normative_wire_format"] is False
assert data["profile_id"] == "FME-FER-AFFINE-2D-BINARY-V1"
assert isinstance(data["vectors"], list)
assert data["vectors"]

for vector in data["vectors"]:
    path_value = vector["path"]

    assert isinstance(path_value, str)
    assert set(path_value) <= {"0", "1"}
    assert isinstance(vector["depth"], int)
    assert vector["depth"] >= 0
    assert len(path_value) == vector["depth"]

    int(vector["p"])
    int(vector["q"])

print("repository baseline audit: conformance fixture structure: PASS")
PY

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_004_conformance_expansion.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_005_benchmark_characterization.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_006_baseline_fer_canonical_encoding.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_007_cryptographic_registry_preimage.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_008_registered_sha2_digest.py


PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_009_sra_canonical_serialization.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_010_sra_commitment_profile.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_011_sra_stable_identity.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_012_authority_materialization.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_013_primary_trunk.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_014_topology_address.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_015_authority_identity.py

PYTHONDONTWRITEBYTECODE=1 \
    python3 scripts/audit/audit_phase_016_structural_operation.py

printf '%s\n' \
    "repository baseline audit: required files: PASS" \
    "repository baseline audit: toolchain pin: PASS" \
    "repository baseline audit: Apache-2.0 posture: PASS" \
    "repository baseline audit: FER profile binding: PASS" \
    "repository baseline audit: unsafe-code guard: PASS" \
    "repository baseline audit: PASS"
