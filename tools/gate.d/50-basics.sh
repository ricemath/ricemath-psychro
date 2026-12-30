# Basic rules of the repository, the parts list and the pkg-config file of the C library.
step "basics: the check tool finds each fault of a bad tree"
python3 -I tools/check_basics.py --self-test
step "basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
basics_tmp=$(mktemp -d)
trap 'rm -rf "$basics_tmp"' EXIT
lib=ricemath_psychro_capi
python3 -I tools/make_sbom.py ricemath-psychro-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/generated/ricemath_psychro.h "$basics_tmp/pkg/include/"
cp "target/release/lib$lib.so" "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" "$lib"
sed 's|"../generated/ricemath_psychro.h"|<ricemath_psychro.h>|' capi/examples/example.c > "$basics_tmp/example.c"
flags=$(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs "$lib")
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror -pedantic "$basics_tmp/example.c" $flags -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > /dev/null
