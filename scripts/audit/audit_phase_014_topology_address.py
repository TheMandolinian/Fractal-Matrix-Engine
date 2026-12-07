"""Phase 014 topology address regression audit."""

from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "crates/fme-authority"


def require(condition, message):
    if not condition:
        raise SystemExit(f"Phase 014: {message}: FAIL")


source = (CRATE / "src/topology_address_v1.rs").read_text()
lib = (CRATE / "src/lib.rs").read_text()
manifest = (CRATE / "Cargo.toml").read_text()

spec = (
    ROOT / "conformance/topology-address-v1/TOPOLOGY_ADDRESS_V1.md"
).read_text()

profile = "FME-TOPOLOGY-ADDRESS-DESCRIPTOR-V1"

require(profile in source and profile in spec, "profile binding")
require("pub mod topology_address_v1;" in lib, "module export")
require(
    'fme-fer = { path = "../fme-fer" }' in manifest,
    "internal FER dependency",
)

require("pub path:" not in source, "path privacy")
require("pub state:" not in source, "state privacy")
require(source.count("```compile_fail,") == 2, "compile-fail coverage")

for primitive in (
    "encode_path",
    "decode_path",
    "encode_exact_state",
    "decode_exact_state",
    "evaluate",
):
    require(primitive in source, f"FER primitive reuse: {primitive}")

for invariant in (
    "Topology descriptor != Stable Authority Identity",
    "Topology descriptor != structural authorization",
    "Valid mathematical position != operational placement",
    "Coordinate equality != authority identity equality",
    "Canonical representation != cryptographic commitment",
):
    require(invariant in spec, invariant)

subprocess.run(
    [
        sys.executable,
        str(ROOT / "scripts/conformance/generate_topology_address_v1.py"),
        "--check",
    ],
    check=True,
)

print("Phase 014 topology descriptor regression audit: PASS")
