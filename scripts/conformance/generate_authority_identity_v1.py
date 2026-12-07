#!/usr/bin/env python3

"""Secondary reference reproduction of Phase 015 identity derivation."""

import argparse
import csv
import hashlib
import io
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

PROFILE = b"FME-AUTHORITY-STABLE-IDENTITY-V1"
SRA_PROFILE = b"FME-SRA-STABLE-IDENTITY-V1"
SRA_COMMITMENT = b"FME-SRA-COMMITMENT-V1"
SRA_DOMAIN = b"FME/SINGULARITY/V1"
DOMAIN = b"FME/AUTHORITY_DOMAIN/V1"
DECLARATION_PROFILE = b"FME-PRIMARY-TRUNK-DECLARATION-V1"

SUITES = {
    "SHA2-256": hashlib.sha256,
    "SHA2-512": hashlib.sha512,
}

ALLOWED = (
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    b"abcdefghijklmnopqrstuvwxyz"
    b"0123456789-_."
)

TARGET = (
    ROOT
    / "conformance/authority-identity-v1"
    / "authority-identity-v1.tsv"
)


def require(condition, message):
    if not condition:
        raise SystemExit(f"Phase 015 reference: {message}: FAIL")


def lp(value):
    return len(value).to_bytes(8, "big") + value


def preimage(domain, payload):
    return b"FMEP\x01" + lp(domain) + lp(payload)


def load_roots():
    path = (
        ROOT
        / "conformance/sra-identity-v1"
        / "sra-identity-v1.json"
    )

    fixture = json.loads(path.read_text(encoding="utf-8"))

    require(
        fixture["profile_id"] == SRA_PROFILE.decode("ascii"),
        "historical SRA profile",
    )

    roots = {}

    for vector in fixture["identity_vectors"]:
        identity = vector["identity"]
        suite = vector["hash_suite_identifier"]

        canonical = bytes.fromhex(vector["canonical_sra_hex"])
        historical_preimage = preimage(SRA_DOMAIN, canonical)
        digest = SUITES[suite](historical_preimage).digest()

        require(
            historical_preimage.hex() == vector["preimage_hex"],
            "historical SRA preimage preservation",
        )

        require(
            digest.hex() == vector["commitment_digest_hex"],
            "historical SRA digest preservation",
        )

        require(
            identity["profile_id"] == SRA_PROFILE.decode("ascii")
            and identity["commitment_profile_id"]
            == SRA_COMMITMENT.decode("ascii")
            and identity["domain_identifier"]
            == SRA_DOMAIN.decode("ascii")
            and identity["hash_suite_identifier"] == suite
            and identity["digest_hex"] == digest.hex(),
            "historical typed identity preservation",
        )

        require(vector["id"] not in roots, "unique root vector")

        roots[vector["id"]] = vector

    require(len(roots) == 10, "historical root vector inventory")

    return roots


def load_topologies():
    path = (
        ROOT
        / "conformance/topology-address-v1"
        / "topology-address-v1.tsv"
    )

    with path.open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))

    topologies = {
        row["path"]: bytes.fromhex(row["canonical_descriptor_hex"])
        for row in rows
    }

    require(len(topologies) == len(rows), "unique topology paths")

    return topologies


def encode_material(root, declaration, hh_profile, topology, suite):
    require(bool(declaration), "nonempty declaration")
    require(suite in SUITES, "registered identity suite")

    if not hh_profile:
        raise ValueError("EmptyHashHelixProfile")

    if any(byte not in ALLOWED for byte in hh_profile):
        raise ValueError("InvalidHashHelixProfile")

    return (
        b"FMEI\x01"
        + lp(PROFILE)
        + lp(SRA_PROFILE)
        + lp(SRA_COMMITMENT)
        + lp(SRA_DOMAIN)
        + lp(root["hash_suite_identifier"].encode("ascii"))
        + lp(bytes.fromhex(root["identity"]["digest_hex"]))
        + b"\x01"
        + lp(DECLARATION_PROFILE)
        + lp(declaration)
        + lp(hh_profile)
        + lp(topology)
        + lp(suite.encode("ascii"))
    )


FIELDS = [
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
    "payload_hex",
    "preimage_hex",
    "identity_digest_hex",
    "expected_error",
]


def generate():
    roots = load_roots()
    topologies = load_topologies()
    rows = []

    def add(
        case_id,
        root_id,
        declaration,
        hh_profile,
        path,
        suite,
        expected_error="",
    ):
        root = roots[root_id]
        topology = topologies[path]

        row = {
            "id": case_id,
            "kind": "failure" if expected_error else "success",
            "root_vector_id": root_id,
            "namespace_hex": root["namespace_hex"],
            "root_seed_hex": (
                root["root_seed_hex"]
                if root["root_seed_hex"] is not None
                else "-"
            ),
            "root_suite": root["hash_suite_identifier"],
            "root_digest_hex": root["identity"]["digest_hex"],
            "declaration_hex": declaration.hex(),
            "hashhelix_profile_hex": hh_profile.hex(),
            "path": path,
            "topology_hex": topology.hex(),
            "identity_suite": suite,
            "payload_hex": "",
            "preimage_hex": "",
            "identity_digest_hex": "",
            "expected_error": expected_error or "-",
        }

        try:
            payload = encode_material(
                root, declaration, hh_profile, topology, suite
            )
        except ValueError as error:
            require(
                str(error) == expected_error,
                f"{case_id}: expected rejection",
            )
        else:
            require(not expected_error, f"{case_id}: unexpected success")

            framed = preimage(DOMAIN, payload)

            row["payload_hex"] = payload.hex()
            row["preimage_hex"] = framed.hex()
            row["identity_digest_hex"] = (
                SUITES[suite](framed).hexdigest()
            )

        rows.append(row)

    declaration = b"primary-trunk-A"
    hh = b"TEST-HASHHELIX-V1"
    root_id = "baseline_absent_sha2-256"

    # All ten historical roots crossed with both identity suites.
    for historical_id in roots:
        for suite in SUITES:
            add(
                f"{historical_id}__{suite.lower()}",
                historical_id,
                declaration,
                hh,
                "",
                suite,
            )

    # Identity-bearing field variation.
    variations = [
        ("declaration_b", b"primary-trunk-B", hh, ""),
        ("binary_declaration", bytes.fromhex("00ff8041"), hh, ""),
        ("hashhelix_profile_b", declaration, b"TEST-HASHHELIX-V2", ""),
        ("hashhelix_case", declaration, b"test-hashhelix-v1", ""),
        ("profile_punctuation", declaration, b"TEST_HH.V1", ""),
        ("topology_zero", declaration, hh, "0"),
        ("topology_one", declaration, hh, "1"),
        ("topology_zero_zero", declaration, hh, "00"),
        ("boundary_a_bc", b"a", b"bc", ""),
        ("boundary_ab_c", b"ab", b"c", ""),
    ]

    for case_id, material, profile, path in variations:
        add(
            case_id,
            root_id,
            material,
            profile,
            path,
            "SHA2-256",
        )

    # Deterministic malformed identifier rejection.
    failures = [
        ("empty_profile", b"", "EmptyHashHelixProfile"),
        ("space_profile", b"HH V1", "InvalidHashHelixProfile"),
        ("slash_profile", b"HH/V1", "InvalidHashHelixProfile"),
        ("nul_profile", b"HH\x00V1", "InvalidHashHelixProfile"),
        ("tab_profile", b"HH\tV1", "InvalidHashHelixProfile"),
        ("unicode_profile", "HH-é".encode("utf-8"),
         "InvalidHashHelixProfile"),
        ("newline_profile", b"HH\nV1", "InvalidHashHelixProfile"),
    ]

    for case_id, profile, error in failures:
        add(
            case_id,
            root_id,
            declaration,
            profile,
            "",
            "SHA2-256",
            error,
        )

    successes = [r for r in rows if r["kind"] == "success"]
    rejected = [r for r in rows if r["kind"] == "failure"]

    require(len(successes) == 30, "30 positive vectors")
    require(len(rejected) == 7, "7 negative vectors")
    require(len({r["id"] for r in rows}) == 37, "unique vector IDs")

    require(
        len({r["payload_hex"] for r in successes}) == 30,
        "distinct canonical positive payloads",
    )

    require(
        len({
            (r["identity_suite"], r["identity_digest_hex"])
            for r in successes
        }) == 30,
        "distinct typed positive identities",
    )

    boundary_a = next(r for r in rows if r["id"] == "boundary_a_bc")
    boundary_b = next(r for r in rows if r["id"] == "boundary_ab_c")

    require(
        boundary_a["payload_hex"] != boundary_b["payload_hex"],
        "variable-length boundary distinction",
    )

    output = io.StringIO(newline="")

    writer = csv.DictWriter(
        output,
        fieldnames=FIELDS,
        delimiter="\t",
        lineterminator="\n",
    )

    writer.writeheader()
    writer.writerows(rows)

    return output.getvalue().encode("utf-8")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()

    expected = generate()

    if args.check:
        require(TARGET.is_file(), "fixture exists")
        require(TARGET.read_bytes() == expected, "fixture reproduction")
    else:
        TARGET.write_bytes(expected)

    print("Phase 015 historical SRA preservation: PASS")
    print("Phase 015 reference vectors: 30 positive / 7 negative: PASS")
    print("Phase 015 canonical field boundaries: PASS")
    print("Phase 015 secondary reference reproduction: PASS")


if __name__ == "__main__":
    main()
