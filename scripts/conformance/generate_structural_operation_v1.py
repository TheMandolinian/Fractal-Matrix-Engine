#!/usr/bin/env python3

"""Secondary reference reproduction of Phase 016 FMEO framing."""

import argparse
import csv
import io
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

PROFILE = b"FME-STRUCTURAL-OPERATION-V1"

SOURCE = (
    ROOT
    / "conformance/authority-identity-v1"
    / "authority-identity-v1.tsv"
)

TARGET = (
    ROOT
    / "conformance/structural-operation-v1"
    / "structural-operation-v1.tsv"
)

SOURCE_FIELDS = [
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
    "identity_payload_hex",
    "operation_hex",
    "expected_error",
]


def require(condition, message):
    if not condition:
        raise SystemExit(
            f"Phase 016 reference: {message}: FAIL"
        )


def lp(value):
    return len(value).to_bytes(8, "big") + value


def encode_operation(identity_payload):
    require(
        identity_payload.startswith(b"FMEI\x01"),
        "sealed identity payload framing",
    )

    return (
        b"FMEO\x01"
        + lp(PROFILE)
        + b"\x01"
        + lp(identity_payload)
    )


def generate():
    with SOURCE.open(
        encoding="utf-8", newline=""
    ) as stream:
        reader = csv.DictReader(
            stream, delimiter="\t"
        )

        require(
            reader.fieldnames == SOURCE_FIELDS,
            "sealed source fixture schema",
        )

        source_rows = list(reader)

    require(
        len(source_rows) == 37,
        "37 inherited identity cases",
    )

    rows = []

    for source in source_rows:
        row = {
            field: source[field]
            for field in FIELDS
            if field in source
        }

        row["identity_payload_hex"] = source["payload_hex"]
        row["operation_hex"] = "-"

        if source["kind"] == "success":
            require(
                source["expected_error"] == "-",
                "positive source error sentinel",
            )

            payload = bytes.fromhex(
                source["payload_hex"]
            )

            operation = encode_operation(payload)

            row["operation_hex"] = operation.hex()

        elif source["kind"] == "failure":
            require(
                source["expected_error"] in {
                    "EmptyHashHelixProfile",
                    "InvalidHashHelixProfile",
                },
                "inherited rejection class",
            )

            require(
                not source["payload_hex"]
                and not source["preimage_hex"]
                and not source["identity_digest_hex"],
                "rejected source has no identity output",
            )

            row["identity_payload_hex"] = "-"

        else:
            raise SystemExit(
                "Phase 016 reference: "
                "unsupported source vector kind"
            )

        rows.append(row)

    positive = [
        row for row in rows
        if row["kind"] == "success"
    ]

    negative = [
        row for row in rows
        if row["kind"] == "failure"
    ]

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
        "distinct canonical operation bytes",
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
        "complete historical and identity suite coverage",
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

    result = output.getvalue().encode("utf-8")

    require(
        all(
            not line.endswith((b"\t", b" "))
            for line in result.splitlines()
        ),
        "fixture trailing whitespace prohibition",
    )

    return result


def main():
    parser = argparse.ArgumentParser()

    parser.add_argument(
        "--check",
        action="store_true",
    )

    args = parser.parse_args()

    expected = generate()

    if args.check:
        require(
            TARGET.is_file(),
            "fixture exists",
        )

        require(
            TARGET.read_bytes() == expected,
            "exact fixture reproduction",
        )

    else:
        TARGET.write_bytes(expected)

    print(
        "Phase 016 reference: "
        "sealed identity fixture consumption: PASS"
    )

    print(
        "Phase 016 reference: "
        "30 positive / 7 inherited negative: PASS"
    )

    print(
        "Phase 016 reference: "
        "historical and identity suite coverage: PASS"
    )

    print(
        "Phase 016 reference: "
        "canonical operation framing: PASS"
    )

    print(
        "Phase 016 reference: "
        "secondary reference reproduction: PASS"
    )


if __name__ == "__main__":
    main()
