//! Repository test: the 16 functions of the `nome` row are in the uncertainty scope page and in the
//! functions page. It reads files outside the crate package, so `Cargo.toml` leaves it out of the package.

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const PAGE: &str = include_str!("../docs/pages/functions.md");

const NAMES: [&str; 16] = [
    "jacobi_sn_cn_dn",
    "jacobi_sn",
    "jacobi_cn",
    "jacobi_dn",
    "jacobi_am",
    "jacobi_epsilon",
    "jacobi_zeta",
    "jacobi_sn_any_m",
    "jacobi_cn_any_m",
    "jacobi_dn_any_m",
    "jacobi_sn_cn_dn_any_m",
    "jacobi_arcsn",
    "jacobi_arccn",
    "jacobi_arcdn",
    "nome",
    "parameter_from_nome",
];

#[test]
fn all_sixteen_functions_have_their_documentation() {
    for name in NAMES {
        let row = format!("| `{name}` | yes");
        assert!(
            SCOPE.contains(&row),
            "{name} is not in docs/uncertainty-scope.md"
        );
        let page = format!("`{name}_u(");
        assert!(
            PAGE.contains(&page),
            "{name} is not in docs/pages/functions.md"
        );
    }
    assert!(PAGE.contains("The `_propagate` form takes arrays"));
}
