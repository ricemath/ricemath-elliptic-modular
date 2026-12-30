# Small rules of the repository, parts list and pkg-config file of the C library.
step "basics: files, one version, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
basics_dir=$(mktemp -d)
repo_dir=$PWD
python3 -I tools/make_sbom.py ricemath-elliptic-modular-capi "$basics_dir/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$basics_dir/capi.cdx.json"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/ricemath_elliptic.h capi/include/ricemath_elliptic_uncertain.h "$basics_dir/pkg/include/"
cp target/release/libricemath_elliptic_modular_capi.so "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_elliptic_modular_capi
(
  export PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig"
  cc -std=c99 -Wall -Wextra -Werror -pedantic $(pkg-config --cflags ricemath_elliptic_modular_capi) "$repo_dir/capi/tests/smoke.c" $(pkg-config --libs ricemath_elliptic_modular_capi) -Wl,-rpath,"$basics_dir/pkg/lib" -lm -o "$basics_dir/smoke"
)
"$basics_dir/smoke"
rm -rf "$basics_dir"
