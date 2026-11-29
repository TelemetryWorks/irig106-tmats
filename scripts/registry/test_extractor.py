"""Independent synthetic cell/driver tests; no real PDF tool runs locally."""
import copy
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("extract_source", ROOT / "extract-source.py")
M = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)


def line(x, y, text, end=None):
    return f'<line xMin="{x}" yMin="{y}" xMax="{end or x+10}" yMax="{y+10}"><word>{escape(text)}</word></line>'


def xml(lines, footer="9-10", table="9-2"):
    header = line(250, 74, "Table " + table + ".") + line(386, 555, footer)
    return ('<html xmlns="http://www.w3.org/1999/xhtml"><page width="792.000000" height="612.000000">' + header + ''.join(lines) + '</page></html>').encode()


def scope(codes=None):
    return [{"pdf_page": 1, "printed_page": "9-10", "table": "9-2", "columns": [40,150,225,480,752], "body_y": [112,550], "headings": [], "expected_codes": codes or ["G\\PN"]}]


def cells():
    return [line(41,115,"PROGRAM"), line(41,129,"NAME"), line(154,115,"G\\PN"), line(229,115,"Allowed when: Always"), line(483,114,"Name of program.")]


class ExtractionTests(unittest.TestCase):
    def test_exact_cells_locations_and_reading_order(self):
        # Independent synthetic order/rectangle oracle, deliberately shuffled XML.
        rows, context = M.extract_cells(xml(list(reversed(cells()))), scope())
        self.assertEqual(context, [])
        self.assertEqual(rows[0]["cells"]["parameter"], [[1,"41","115","51","125","PROGRAM"], [1,"41","129","51","139","NAME"]])
        self.assertEqual(rows[0]["cells"]["code_name"][0][-1], "G\\PN")
        self.assertEqual(rows[0]["cells"]["definition"][0][-1], "Name of program.")
        self.assertEqual(rows[0]["status"], "source-only")

    def test_font_top_alignment_does_not_steal_next_definition(self):
        rows, _ = M.extract_cells(xml(cells() + [line(483,146,"prior final line"),line(41,150,"TEST ITEM"),line(154,150,"G\\TA"),line(229,150,"Allowed"),line(483,149,"new definition")]),scope(["G\\PN","G\\TA"]))
        self.assertEqual([r[-1] for r in rows[0]["cells"]["definition"]], ["Name of program.","prior final line"])
        self.assertEqual([r[-1] for r in rows[1]["cells"]["definition"]], ["new definition"])

    def test_context_is_retained_not_silently_added_to_usage(self):
        specs = scope(); specs[0]["headings"] = [["140","table note"]]
        rows, context = M.extract_cells(xml(cells()+[line(41,140,"table note",end=500)]),specs)
        self.assertEqual(context, [[1,"41","140","500","150","table note"]])
        self.assertEqual(len(rows[0]["cells"]["usage"]),1)
        with self.assertRaisesRegex(ValueError,"missing configured"):
            M.extract_cells(xml(cells()),specs)

    def test_missing_extra_duplicate_or_wrapped_codes_refuse(self):
        for codes in [["G\\TA"],["G\\PN","G\\TA"],["G\\PN","G\\PN"]]:
            with self.subTest(codes=codes), self.assertRaises(ValueError):
                M.extract_cells(xml(cells()),scope(codes))
        bad = cells();bad[2] = line(154,115,"G\\PN broken")
        with self.assertRaisesRegex(ValueError,"unsupported/wrapped"):
            M.extract_cells(xml(bad),scope(["G\\PN broken"]))

    def test_crossed_missing_unassigned_cells_and_bad_page_refuse(self):
        fixtures = [(cells()+[line(140,140,"crossing",end=160)],"crossing"), (cells()[:-1],"missing source cell"),([line(41,125,"NAME"),line(154,125,"G\\PN"),line(229,125,"Allowed"),line(483,124,"Definition"),line(41,112,"unassigned")],"unassigned")]
        for fixture, reason in fixtures:
            with self.subTest(reason=reason), self.assertRaisesRegex(ValueError,reason):
                M.extract_cells(xml(fixture),scope())
        for footer, table in [("9-11","9-2"),("9-10","9-6")]:
            with self.assertRaisesRegex(ValueError,"identity mismatch"):
                M.extract_cells(xml(cells(),footer,table),scope())

    def test_tool_mismatch_refuses_before_missing_pdf_and_no_source_writes(self):
        config={"package":"22.12.0-2+deb12u3","version":"pdftotext version 22.12.0"}
        with tempfile.TemporaryDirectory() as d:
            work=Path(d)
            for text in ["wrong\npdftotext version 22.12.0\n", "22.12.0-2+deb12u3\nwrong\n"]:
                (work/"tool.txt").write_text(text)
                with self.assertRaisesRegex(ValueError,"tool version mismatch"):
                    M.produce(work,config)

    def test_real_wrapper_rejects_stub_versions_before_extracting(self):
        # Test-only fake executables, NOT installing/invoking Poppler locally.
        for package,version in [("wrong","pdftotext version 22.12.0"),("22.12.0-2+deb12u3","wrong")]:
            with tempfile.TemporaryDirectory() as d:
                root=Path(d); tripwire=root/"extracted"
                (root/"dpkg-query").write_text("#!/bin/sh\nprintf '%s\\n' '"+package+"'\n")
                (root/"pdftotext").write_text("#!/bin/sh\nif [ \"$1\" = '-v' ]; then printf '%s\\n' '"+version+"'; else touch '"+str(tripwire)+"'; fi\n")
                for name in ["dpkg-query","pdftotext"]: (root/name).chmod(0o755)
                env=dict(os.environ,PATH=str(root)+":"+os.environ["PATH"])
                result=subprocess.run(["/bin/sh",str(ROOT/"tool.sh"),"extract"],env=env,capture_output=True)
                self.assertEqual(result.returncode,2)
                self.assertIn(b"tool version mismatch",result.stderr)
                self.assertFalse(tripwire.exists())

    def test_check_reextracts_and_refuses_drift_without_overwriting(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);target=root/"baseline";target.mkdir();(target/"rows").write_bytes(b"old")
            (root/"scope.json").write_text(json.dumps({"pdf_sha256":M.sha(b"pdf")}))
            calls=[]
            def run(argv,**kwargs): calls.append(argv)
            with patch.object(M,"ROOT",root),patch.object(M,"validate_pins"),patch.dict(os.environ,{"GITHUB_ACTIONS":"true"}),patch("sys.argv",["extract","--check","--output",str(target)]),patch.object(M.urllib.request,"urlopen",side_effect=lambda *a,**k:io.BytesIO(b"pdf")),patch.object(M.subprocess,"run",side_effect=run),patch.object(M,"produce",return_value={"rows":b"new"}),patch.object(M,"count_summary",return_value="synthetic count"):
                with self.assertRaisesRegex(ValueError,"drift"):
                    M.main()
                self.assertEqual(len(calls),1)
                self.assertEqual(calls[0][-1],"extract")
                self.assertEqual((target/"rows").read_bytes(),b"old")
                with patch.object(M,"produce",return_value={"rows":b"old","g-p-df.rows.jsonl":b"[]"}):
                    (target/"g-p-df.rows.jsonl").write_bytes(b"[]")
                    M.main()
                self.assertEqual(len(calls),2) # no cached extraction on retry/check

    def test_pdf_digest_refuses_before_tool(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);(root/"scope.json").write_text('{"pdf_sha256":"wrong"}')
            with patch.object(M,"ROOT",root),patch.object(M,"validate_pins"),patch.dict(os.environ,{"GITHUB_ACTIONS":"true"}),patch("sys.argv",["extract","--check","--output",d]),patch.object(M.urllib.request,"urlopen",return_value=io.BytesIO(b"pdf")),patch.object(M.subprocess,"run") as run:
                with self.assertRaisesRegex(ValueError,"SHA mismatch before tool"): M.main()
                run.assert_not_called()

    def test_declared_tool_pins_match_real_container_recipe_and_wrapper(self):
        config=json.loads((ROOT/"scope.json").read_text())
        M.validate_pins(config)
        for key in ["container_base","package","version","snapshot"]:
            changed=copy.deepcopy(config); changed[key]="wrong"
            with self.subTest(key=key),self.assertRaisesRegex(ValueError,"pin mismatch"):
                M.validate_pins(changed)

    def test_continuation_stays_with_prior_row_across_page_header(self):
        import xml.etree.ElementTree as ET
        root=ET.fromstring(xml(cells()))
        second=ET.fromstring(xml([line(229,115,"continuation"),line(41,150,"TEST ITEM"),line(154,150,"G\\TA"),line(229,150,"Allowed"),line(483,149,"new definition")],footer="9-11"))
        root.append(list(second)[0])
        specs=scope()+scope(["G\\TA"])
        specs[1].update(pdf_page=2,printed_page="9-11")
        rows,_=M.extract_cells(ET.tostring(root),specs)
        self.assertEqual([r[-1] for r in rows[0]["cells"]["usage"]],["Allowed when: Always","continuation"])
        self.assertEqual(rows[0]["cells"]["usage"][-1][0],2)
        self.assertEqual([r[-1] for r in rows[1]["cells"]["usage"]],["Allowed"])

    @unittest.skipUnless((ROOT.parent.parent/"registry/source/g-p-df.rows.jsonl").is_file(),"bootstrap: CI has not produced baseline yet")
    def test_source_fixed_inventory_and_prose_survive_extraction(self):
        # Independently read 106-24R1 Table 9-2 pp. 9-10..13 and Table 9-6
        # pp. 9-95..98. These expected names are not produced by the extractor.
        path=ROOT.parent.parent/"registry/source/g-p-df.rows.jsonl"
        rows=[json.loads(line) for line in path.read_text().splitlines()]
        expected_g=["PN","TA","FN","106","OD","RN","RD","UN","UD","TN","POC\\N","POC1-n","POC2-n","POC3-n","POC4-n","DSI\\N","DSI-n","DST-n","DSC-n","TI1","TI2","TI3","SC","SHA","COM"]
        expected=["G\\"+name for name in expected_g]+["P-d\\D"+str(i) for i in range(1,9)]+["P-d\\F"+str(i) for i in range(1,5)]
        self.assertEqual([r["code_name"] for r in rows if r["status"]=="source-only"],expected)
        self.assertEqual([r["code_name"] for r in rows if r["status"]=="out-of-scope"],["P-d\\DLN","P-d\\TF","P-d\\CRC"])
        by_code={r["code_name"]:r for r in rows}
        text=lambda code,cell:"\n".join(line[-1] for line in by_code[code]["cells"][cell])
        self.assertIn("Use a leading 0 if necessary.",text("G\\106","definition"))
        self.assertEqual(text("P-d\\D1","parameter"),"PCM CODE")
        self.assertEqual(text("P-d\\D2","definition"),"Data rate in bits per second.")
        self.assertIn("Number of bits in",text("P-d\\F1","definition"))
        self.assertIn("Default: U",text("P-d\\D3","usage"))
        self.assertEqual({line[0] for line in by_code["P-d\\D3"]["cells"]["usage"]},{101,102})
        self.assertEqual({line[0] for line in by_code["P-d\\D7"]["cells"]["usage"]},{102,103})
        self.assertTrue(text("G\\RD","definition").startswith("Date of revision."))
        provenance=json.loads(path.with_name("g-p-df.provenance.json").read_text())
        self.assertEqual(provenance["rows_sha256"],M.sha(path.read_bytes()))
        self.assertEqual(provenance["human_comparison"],"pending")
        self.assertIs(provenance["runtime_ready"],False)

    def test_summary_counts_actual_rows_including_empty_input(self):
        self.assertEqual(M.count_summary(b''), "0 source rows, 0 selected; human comparison pending")
        rows = b'{"status":"source-only"}\n{"status":"out-of-scope"}\n{"status":"source-only"}\n'
        self.assertEqual(M.count_summary(rows), "3 source rows, 2 selected; human comparison pending")

    def test_check_missing_baseline_never_writes(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaisesRegex(ValueError,"missing baseline"):
                M.compare_or_write({"rows":b"new"},Path(d),True)
            self.assertEqual(list(Path(d).iterdir()),[])


if __name__ == "__main__": unittest.main()
