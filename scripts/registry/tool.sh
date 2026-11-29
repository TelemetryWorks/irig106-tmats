#!/bin/sh
set -eu
export LC_ALL=C
package=$(dpkg-query -W -f='${Version}' poppler-utils)
version=$(pdftotext -v 2>&1 | head -n 1)
if [ "$package" != '22.12.0-2+deb12u3' ] || [ "$version" != 'pdftotext version 22.12.0' ]; then
    echo 'refused: PDF extraction tool version mismatch' >&2
    exit 2
fi
printf '%s\n' "$package" "$version" > /output/tool.txt
dpkg-query -W -f='${Package}\t${Version}\n' | sort > /output/packages.txt
sha256sum /usr/bin/pdftotext > /output/tool-binary.txt
case "${1:-extract}" in
  extract)
    pdftotext -raw /input/Chapter9.pdf /output/Chapter9.raw.txt
    pdftotext -bbox-layout /input/Chapter9.pdf /output/Chapter9.bbox.html ;;
  render)
    pdftoppm -f 16 -l 19 -r 144 -png /input/Chapter9.pdf /output/G
    pdftoppm -f 101 -l 104 -r 144 -png /input/Chapter9.pdf /output/P-DF ;;
  *) echo 'unknown extraction-tool operation' >&2; exit 2 ;;
esac
