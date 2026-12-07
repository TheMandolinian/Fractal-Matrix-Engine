"""Phase 012 materialization boundary regression audit."""

from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "crates/fme-authority"

def require(condition, message):
    if not condition:
        raise SystemExit(f"Phase 012: {message}: FAIL")

manifest = tomllib.loads(
    (CRATE / "Cargo.toml").read_text()
)
workspace = tomllib.loads(
    (ROOT / "Cargo.toml").read_text()
)

require(
    "crates/fme-authority" in workspace["workspace"]["members"],
    "workspace membership",
)

require(
    manifest["dependencies"] == {
        "fme-sra": {"path": "../fme-sra"},
        "fme-fer": {"path": "../fme-fer"},
        "fme-crypto": {"path": "../fme-crypto"},
    },
    "production dependency boundary (Phase 015 extension)",
)

require(
    manifest.get("dev-dependencies", {}) == {},
    "test dependency boundary",
)

print("Phase 012: workspace and dependency boundary: PASS")

lib = (CRATE / "src/lib.rs").read_text()
source = (CRATE / "src/materialization_v1.rs").read_text()

require(
    "#![forbid(unsafe_code)]" in lib,
    "unsafe-code prohibition",
)

require(
    "FME-AUTHORITY-MATERIALIZATION-BOUNDARY-V1" in source,
    "profile identity",
)

require(
    "root_identity: StableSraIdentityV1," in source,
    "typed historical root binding",
)

require(
    "pub root_identity:" not in source
    and "pub path:" not in source,
    "candidate field encapsulation",
)

require(
    source.count("```compile_fail,") == 2,
    "compile-fail coverage inventory",
)

print("Phase 012: candidate representation boundary: PASS")

spec = (
    ROOT
    / "conformance/authority-materialization-v1"
    / "AUTHORITY_MATERIALIZATION_V1.md"
).read_text()

for invariant in (
    "Mathematical possibility != materialized authority",
    "FER result != operational authority",
    "Stable SRA Identity != structural authorization",
    "Candidate declaration != accepted declaration",
    "Topology coordinate != Stable Authority Identity",
):
    require(invariant in spec, invariant)

print("Phase 012: architectural invariant inventory: PASS")
print("Phase 012 materialization boundary audit: PASS")
