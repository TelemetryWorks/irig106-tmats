# Merged-code-line regression evidence

`merged-code-lines.xml` preserves the 17 original `<line>` subtrees identified
by the independent review of #157 at ae24bea5. Only the enclosing page `number`
is added to identify the source; word text and all line/word coordinates are
unchanged. This is test evidence, not a hand-edited generated source-row file.

Input: 106-24R1 Chapter9.pdf SHA-256
`dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.
Pinned pdftotext bbox SHA-256
`a7d3e4af7eef98e13fd64bf075bcfde2beadde214cbb8267e72327e26ac89f92`.
The literal locations/code names and column boundaries are in
`MERGED_STARTS` in `test_all_tables.py`. Both the cell splitter and a complete
three-row extraction are checked for each case, including following usage and
definition assignment. No PDF tool or dependency is needed to run these tests.
