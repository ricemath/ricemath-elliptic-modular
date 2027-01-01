# The report is repository evidence, so this test runs outside the source package.
step "SVERIF: current grade matches open findings"
mkdir -p target/sverif
rustfmt --edition 2024 --check tests/sverif/report_recheck.rs
CARGO_MANIFEST_DIR="$PWD" nice -n 10 rustc --edition 2024 --deny warnings --test tests/sverif/report_recheck.rs -o target/sverif/report-recheck
target/sverif/report-recheck
