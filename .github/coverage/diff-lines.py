"""Report LCOV line hits on changed Rust lines, with unmeasured lines separate."""
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys


def git(*args):
    return subprocess.check_output(["git", *args], text=True)


def changed_lines(base, head):
    names = git("diff", "--name-status", "-z", "--find-renames",
                "--diff-filter=AMRT", base, head)
    entries = iter(names.rstrip("\0").split("\0")) if names else iter(())
    for status in entries:
        paths = [next(entries)]
        if status.startswith("R"):
            paths.append(next(entries))
        name = paths[-1]
        path = PurePosixPath(name)
        if (path.suffix != ".rs" or path.parts[0] != "packages"
                or "src" not in path.parts or {"examples", "tests"}.intersection(path.parts)):
            continue
        patch = git("diff", "--no-color", "--no-ext-diff", "--no-textconv",
                    "--find-renames", "-U0", base, head, "--", *paths)
        ranges = re.findall(r"^@@ .* \+(\d+)(?:,(\d+))? @@.*$", patch, re.M)
        yield name, {line for start, count in ranges
                     for line in range(int(start), int(start) + int(count or "1"))}


def lcov_lines(report):
    records = {}
    hits = None
    for record in report.splitlines():
        if record.startswith("SF:"):
            path = PurePosixPath(record[3:])
            if path.is_absolute() or ".." in path.parts:
                raise ValueError("Expected repository-relative LCOV source paths")
            hits = records.setdefault(path.as_posix(), {})
        elif record.startswith("DA:") and hits is not None:
            line, count, *_ = record[3:].split(",")
            line = int(line)
            hits[line] = hits.get(line, False) or int(count) > 0
        elif record == "end_of_record":
            hits = None
    return records


def compare(base, head, records):
    merge_base = git("merge-base", base, head).strip()
    report = dict(base=base, head=head, merge_base=merge_base, covered=0, instrumented=0,
                  changed_without_records=0, files=[])
    for name, changed in changed_lines(merge_base, head):
        hits = records.get(name, {})
        missed = sorted(line for line in changed & hits.keys() if not hits[line])
        measured = len(changed & hits.keys())
        unknown = len(changed - hits.keys())
        report["files"].append(dict(path=name, instrumented=measured, missed_lines=missed,
                                    without_records=unknown, has_record=name in records))
        report["instrumented"] += measured
        report["covered"] += measured - len(missed)
        report["changed_without_records"] += unknown
    if not report["instrumented"]:
        raise SystemExit("No instrumented changed Rust lines")
    report["line_percent"] = round(report["covered"] * 100 / report["instrumented"], 2)
    return report


if __name__ == "__main__":
    base, head, lcov, output = sys.argv[1:]
    report = compare(base, head, lcov_lines(Path(lcov).read_text(encoding="utf-8")))
    Path(output).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
