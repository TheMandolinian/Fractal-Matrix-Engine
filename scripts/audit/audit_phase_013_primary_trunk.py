"""Phase 013 Primary Trunk declaration regression audit."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "crates/fme-authority"


def require(condition, message):
    if not condition:
        raise SystemExit(f"Phase 013: {message}: FAIL")


source = (CRATE / "src/primary_trunk_v1.rs").read_text()
lib = (CRATE / "src/lib.rs").read_text()
spec = (
    ROOT / "conformance/primary-trunk-declaration-v1"
    / "PRIMARY_TRUNK_DECLARATION_V1.md"
).read_text()

profile = "FME-PRIMARY-TRUNK-DECLARATION-V1"

require(profile in source and profile in spec, "profile binding")
require("pub mod primary_trunk_v1;" in lib, "module export")
require("candidate: MaterializationCandidateV1," in source,
        "typed candidate retention")
require("pub candidate:" not in source, "candidate privacy")
require("pub declaration_material:" not in source, "material privacy")
require(source.count("```compile_fail,") == 2,
        "compile-fail coverage")

for invariant in (
    "Prospective declaration != accepted declaration",
    "Declaration material != canonical wire representation",
    "Stable SRA Identity != structural authorization",
    "Declaration equality != Stable Authority Identity",
    "Declaration construction != operational materialization",
):
    require(invariant in spec, invariant)

print("Phase 013 declaration boundary audit: PASS")
