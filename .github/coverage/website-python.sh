#!/usr/bin/env bash
set -euo pipefail
python3 -m venv "$RUNNER_TEMP/coverage-venv"
py="$RUNNER_TEMP/coverage-venv/bin/python"
wheel=https://files.pythonhosted.org/packages/0d/4a/331fe2caf6799d591109bb9c08083080f6de90a823695d412a935622abb2/coverage-7.13.4-py3-none-any.whl
echo "coverage @ $wheel --hash=sha256:1af1641e57cf7ba1bd67d677c9abdbcd6cc2ab7da3bca7fa1e2b7e50e65f2ad0" > "$RUNNER_TEMP/coverage.txt"
"$py" -m pip install --no-deps --only-binary=:all: --require-hashes -r "$RUNNER_TEMP/coverage.txt"
export COVERAGE_FILE="$RUNNER_TEMP/library-website.coverage"
export COVERAGE_RCFILE="$RUNNER_TEMP/library-website.coveragerc"
printf '[run]\nbranch = true\nrelative_files = true\ninclude = docs/website/tools/*.py,scripts/*.py,scripts/depwatch/*.py\n' > "$COVERAGE_RCFILE"
"$py" -B -m coverage run -m unittest discover -s docs/website/tests -v
for module in test_dependency_issues test_watch_config test_gh_public; do
  "$py" -B -m coverage run --append -m unittest discover -s scripts -p "$module.py"
done
"$py" -B -m coverage xml -o "$RUNNER_TEMP/website-python.xml"
python3 - "$RUNNER_TEMP/website-python.xml" <<'PY'
import sys
from pathlib import Path
from xml.etree import ElementTree as ET

report = ET.parse(sys.argv[1])
sources = report.find("sources")
assert sources is not None
sources.clear()
ET.SubElement(sources, "source").text = "."
files = report.findall(".//class")
assert files and all(Path(file.attrib["filename"]).is_file() for file in files)
required = {"scripts/watch_config.py", "scripts/gh_public.py", "scripts/depwatch/collect.py"}
executed = {file.attrib["filename"] for file in files
            if any(int(line.attrib["hits"]) for line in file.findall("lines/line"))}
assert required <= executed
report.write(sys.argv[1], encoding="utf-8", xml_declaration=True)
PY
