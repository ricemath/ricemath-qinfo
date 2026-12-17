"""Write the fixture rows as one number per line, for the COBOL replay program."""

import sys


def main(src: str, dst: str) -> None:
    """Flatten the rows of the fixture file src into the file dst."""
    header = None
    count = 0
    with open(src, encoding="utf-8") as fin, open(dst, "w", encoding="utf-8") as out:
        for line in fin:
            line = line.rstrip("\n")
            if line.startswith("#"):
                continue
            fields = line.split("\t")
            if header is None:
                header = fields
                continue
            row = dict(zip(header, fields))
            ints = [] if row["ints"] == "-" else row["ints"].split(";")
            args = [] if row["args"] == "-" else row["args"].split(";")
            vals = [] if row["o"] == "-" else row["o"].split(";")
            head = [
                "R", row["function"], row["variant"], row["error"], str(len(ints)),
                str(len(args)), str(len(vals)), row["scale"], row["k"],
            ]
            out.write("|".join(head) + "\n")
            for item in ints + args + vals:
                out.write(item + "\n")
            count += 1
    print(f"flattened {count} rows")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
