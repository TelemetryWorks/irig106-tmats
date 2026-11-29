#!/usr/bin/env python3
"""PDF A: CI-only extraction driver; pure cell parsing is unit-testable locally.

No PDF library, source transcription or runtime interpretation. Cell geometry
is explicit source-selection configuration, not a learned reading heuristic.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import urllib.request
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parent
NS = {"x": "http://www.w3.org/1999/xhtml"}
URL = "https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf"
CELLS = ["parameter", "code_name", "usage", "definition"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n"


def verify_tool(text, config):
    if text.splitlines() != [config["package"], config["version"]]:
        raise ValueError("refused: PDF extraction tool version mismatch")


def extract_cells(data, specs, top_padding=3):
    pages = ET.fromstring(data).findall(".//x:page", NS)
    rows, context = [], []
    current = None
    table = None
    for spec in specs:
        number = spec["pdf_page"]
        if not 0 < number <= len(pages):
            raise ValueError("missing PDF page")
        page = pages[number - 1]
        if (page.get("width"), page.get("height")) != ("792.000000", "612.000000"):
            raise ValueError("unexpected page geometry")
        if spec["table"] != table:
            current, table = None, spec["table"]
        page_lines = page.findall(".//x:line", NS)
        if not any(" ".join(w.text or "" for w in line) == spec["printed_page"]
                   and 550 <= float(line.get("yMin")) < 567 for line in page_lines):
            raise ValueError("printed page identity mismatch")
        if not any(" ".join(w.text or "" for w in line) == "Table " + spec["table"] + "."
                   and float(line.get("yMin")) < 100 for line in page_lines):
            raise ValueError("table identity mismatch")
        columns = spec["columns"]
        lines = []
        headings = dict(spec["headings"])
        seen_headings = set()
        for line in page_lines:
            y = float(line.get("yMin"))
            if not spec["body_y"][0] <= y < spec["body_y"][1]:
                continue
            text = " ".join(word.text or "" for word in line)
            record = [number] + [line.get(key) for key in ("xMin", "yMin", "xMax", "yMax")] + [text]
            if line.get("yMin") in headings and text == headings[line.get("yMin")]:
                context.append(record)
                seen_headings.add(line.get("yMin"))
                continue
            x = float(line.get("xMin"))
            column = next((i for i in range(4) if columns[i] <= x < columns[i + 1]), None)
            if column is None or float(line.get("xMax")) > columns[column + 1]:
                raise ValueError("line outside or crossing a source cell")
            lines.append((y, x, column, record))
        if seen_headings != set(headings):
            raise ValueError("missing configured table context")
        lines.sort(key=lambda item: (item[0], item[1]))
        anchors = [(y, record[-1]) for y, _, column, record in lines if column == 1]
        if len({y for y, _ in anchors}) != len(anchors):
            raise ValueError("ambiguous code-cell row boundary")
        if sorted(code for _, code in anchors) != sorted(spec["expected_codes"]):
            raise ValueError("source Code Name inventory mismatch")
        by_y = {}
        for y, code in anchors:
            if not re.fullmatch(r"(?:G|P-d)\\[A-Za-z0-9\\]+(?:-[a-z]+)*", code):
                raise ValueError("unsupported/wrapped code cell; retain unavailable")
            selected = code.startswith("G\\") or re.fullmatch(r"P-d\\[DF][0-9]+", code) is not None
            row = {"code_name": code, "edition": "106-24R1", "table": table,
                   "printed_page": spec["printed_page"], "pdf_page": number,
                   "status": "source-only" if selected else "out-of-scope",
                   "reason": "human comparison pending; no executable interpretation" if selected else "outside G plus P D/F slice",
                   "cells": {key: [] for key in CELLS}}
            rows.append(row)
            by_y[y] = row
        # Vertical intervals use the code-cell anchors, independent of XML flow order.
        for y, _, column, record in lines:
            preceding = [start for start in by_y if start - top_padding <= y]
            if preceding:
                current = by_y[max(preceding)]
            if current is None:
                raise ValueError("unassigned table content before first row")
            current["cells"][CELLS[column]].append(record)
        if anchors:
            current = by_y[max(by_y)]
    codes = [row["code_name"] for row in rows]
    if len(codes) != len(set(codes)):
        raise ValueError("duplicate source row identity")
    for row in rows:
        if not all(row["cells"][cell] for cell in CELLS):
            raise ValueError("missing source cell")
    return rows, context


def produce(work, config):
    verify_tool((work / "tool.txt").read_text(), config)
    pdf, raw, bbox = [(work / name).read_bytes() for name in ("Chapter9.pdf", "Chapter9.raw.txt", "Chapter9.bbox.html")]
    if sha(pdf) != config["pdf_sha256"]:
        raise ValueError("PDF source SHA mismatch")
    rows, context = extract_cells(bbox, config["pages"], config["row_top_padding_points"])
    output = "".join(canonical(row) for row in rows).encode("utf-8")
    provenance = {"format": 1, "pdf_url": URL, "pdf_sha256": sha(pdf),
                  "raw_text_sha256": sha(raw), "bbox_sha256": sha(bbox), "rows_sha256": sha(output),
                  "container_base": config["container_base"], "snapshot": config["snapshot"],
                  "package": config["package"], "tool_version": config["version"],
                  "tool_binary": (work / "tool-binary.txt").read_text().strip(),
                  "packages_sha256": sha((work / "packages.txt").read_bytes()),
                  "producer_sha256": sha(Path(__file__).read_bytes()),
                  "scope_sha256": sha((ROOT / "scope.json").read_bytes()),
                  "dockerfile_sha256": sha((ROOT / "Dockerfile").read_bytes()),
                  "tool_script_sha256": sha((ROOT / "tool.sh").read_bytes()),
                  "commands": [["pdftotext", "-raw", "/input/Chapter9.pdf", "/output/Chapter9.raw.txt"],
                               ["pdftotext", "-bbox-layout", "/input/Chapter9.pdf", "/output/Chapter9.bbox.html"]],
                  "locale": "C", "row_count": len(rows),
                  "selected_rows": sum(row["status"] == "source-only" for row in rows),
                  "human_comparison": "pending", "runtime_ready": False,
                  "table_context": context}
    return {"g-p-df.rows.jsonl": output, "g-p-df.provenance.json": (json.dumps(provenance, ensure_ascii=False, indent=2, sort_keys=True) + "\n").encode("utf-8")}


def compare_or_write(outputs, target, check):
    if check:
        for name, data in outputs.items():
            path = target / name
            if not path.is_file() or path.read_bytes() != data:
                raise ValueError("extracted source drift/missing baseline: " + name)
    else:
        target.mkdir(parents=True, exist_ok=True)
        for name, data in outputs.items():
            (target / name).write_bytes(data)


def count_summary(rows_bytes):
    rows = [json.loads(line) for line in rows_bytes.splitlines()]
    selected = sum(row["status"] == "source-only" for row in rows)
    return f"{len(rows)} source rows, {selected} selected; human comparison pending"


def validate_pins(config):
    dockerfile = (ROOT / "Dockerfile").read_text()
    wrapper = (ROOT / "tool.sh").read_text()
    if ("FROM " + config["container_base"] + "\n" not in dockerfile
            or "poppler-utils=" + config["package"] + " " not in dockerfile
            or dockerfile.count(config["snapshot"]) != 2
            or "'" + config["package"] + "'" not in wrapper
            or "'" + config["version"] + "'" not in wrapper):
        raise ValueError("tool/configuration pin mismatch")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise ValueError("PDF tool is CI-only; pure parser tests may run locally")
    config = json.loads((ROOT / "scope.json").read_text())
    validate_pins(config)
    # Every invocation, including --check, re-extracts from the verified PDF.
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        with urllib.request.urlopen(URL, timeout=60) as response:
            pdf = response.read()
        if sha(pdf) != config["pdf_sha256"]:
            raise ValueError("PDF source SHA mismatch before tool invocation")
        (work / "Chapter9.pdf").write_bytes(pdf)
        subprocess.run(["docker", "run", "--rm", "--platform", "linux/amd64",
                        "--mount", f"type=bind,src={work},dst=/input,readonly",
                        "--mount", f"type=bind,src={work},dst=/output", "tmats-pdf-source", "extract"], check=True)
        outputs = produce(work, config)
        compare_or_write(outputs, args.output, args.check)
        print("checked" if args.check else "produced", count_summary(outputs["g-p-df.rows.jsonl"]))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
