"""Secondary canonical topology descriptor reproduction.

Uses established mathematical conformance vectors as inputs.
Independently reproduces canonical serialization without Rust.
"""

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

SOURCE = (
    ROOT / "conformance/fer-affine-2d-binary-v1/vectors.json"
)

TARGET = (
    ROOT / "conformance/topology-address-v1/topology-address-v1.tsv"
)

PROFILE = b"FME-FER-AFFINE-2D-BINARY-V1"


def u64(value):
    return value.to_bytes(8, "big")


def component(value):
    return u64(len(value)) + value


def fer_header(kind):
    return (
        b"FMEF"
        + bytes([1, kind, len(PROFILE)])
        + PROFILE
    )


def signed_integer(value):
    if value == 0:
        return b"\x00" + u64(0)

    magnitude = abs(value)
    raw = magnitude.to_bytes(
        (magnitude.bit_length() + 7) // 8, "big"
    )

    sign = 1 if value > 0 else 2

    return bytes([sign]) + component(raw)


def path_bytes(path):
    assert set(path) <= {"0", "1"}

    packed = bytearray((len(path) + 7) // 8)

    for index, bit in enumerate(path):
        if bit == "1":
            packed[index // 8] |= 1 << (7 - index % 8)

    return fer_header(1) + u64(len(path)) + packed


def state_bytes(p, q, depth):
    return (
        fer_header(2)
        + u64(depth)
        + signed_integer(p)
        + signed_integer(q)
    )


def descriptor_bytes(path, p, q, depth):
    assert len(path) == depth

    return (
        b"FMET"
        + bytes([1, len(PROFILE)])
        + PROFILE
        + component(path_bytes(path))
        + component(state_bytes(p, q, depth))
    )


def generate():
    data = json.loads(SOURCE.read_text(encoding="utf-8"))

    assert data["profile_id"] == PROFILE.decode("ascii")

    rows = ["path\tcanonical_descriptor_hex"]
    seen = {}

    for vector in data["vectors"]:
        path = vector["path"]

        value = descriptor_bytes(
            path,
            int(vector["p"]),
            int(vector["q"]),
            int(vector["depth"]),
        ).hex()

        if path in seen:
            assert seen[path] == value, "conflicting source vector"
            continue

        seen[path] = value
        rows.append(f"{path}\t{value}")

    assert seen
    assert "" in seen, "missing mathematical root vector"

    return "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()

    expected = generate()

    if args.check:
        assert TARGET.read_text(encoding="utf-8") == expected
        print("Phase 014 secondary serialization reproduction: PASS")
    else:
        TARGET.parent.mkdir(parents=True, exist_ok=True)
        TARGET.write_text(expected, encoding="utf-8")
        print("Phase 014 canonical descriptor fixture: GENERATED")


if __name__ == "__main__":
    main()
