# When a time packet can close setup text

This guide is being built with executable synthetic examples in this PR.
The packets are hand-built examples, not captured Chapter 10 recordings.
The accepted policy is [trust C](../adr/0042-phase-trust-c.md). The final guide
must show byte offsets, full packet headers, setup CSDW bits/text, following
time packets, checksum values, retained findings and actual tmats trust
readings for every policy row. Tests will regenerate the checked document and
fail on any drift before this PR is ready for review.

Closing setup text means choosing a boundary. It does not establish that the
text is complete, unique, governing or semantically usable. Damaged/unchecked
integrity is preserved as evidence and never makes text Incomplete by itself.
