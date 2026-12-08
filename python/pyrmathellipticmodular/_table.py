"""The public function names and parameters of the package; no ctypes, no library load."""

# The C exports added after the initial binding table (the ctypes layer adds their prototypes).
EXTRA_ROWS = """
eisenstein_e2:tau;theta1_prime:z,q;theta2_prime:z,q;theta3_prime:z,q;
theta4_prime:z,q;theta_tau:z,tau;weierstrass_zeta:z,tau;weierstrass_sigma:z,tau;
"""

FUNCTION_ROWS = """
ellipk:m;ellipe:m;carlson_rf:x,y,z;carlson_rd:x,y,z;carlson_rc:x,y;ellipf:phi,m;
ellipe_incomplete:phi,m;carlson_rj:x,y,z,p;carlson_rg:x,y,z;ellippi:n,m;
ellippi_incomplete:n,phi,m;jacobi_sn_cn_dn:u,m;jacobi_sn:u,m;jacobi_cn:u,m;jacobi_dn:u,m;
jacobi_sn_cn_dn_any_m:u,m;jacobi_sn_any_m:u,m;jacobi_cn_any_m:u,m;jacobi_dn_any_m:u,m;
jacobi_am:u,m;jacobi_arcsn:x,m;jacobi_arccn:x,m;jacobi_arcdn:x,m;jacobi_epsilon:u,m;
jacobi_zeta:u,m;
jacobi_sn_cn_dn_complex:z,m;jacobi_sn_complex:z,m;jacobi_cn_complex:z,m;
jacobi_dn_complex:z,m;reduce_tau:tau;dedekind_eta:tau;nome:m;parameter_from_nome:q;
theta1:z,q;theta2:z,q;theta3:z,q;theta4:z,q;eisenstein_e4:tau;eisenstein_e6:tau;
modular_discriminant:tau;klein_j:tau;weierstrass_g2:tau;weierstrass_g3:tau;
weierstrass_p:z,tau;weierstrass_p_prime:z,tau;
"""
FUNCTIONS = {
    name: args.replace(",", " ")
    for entry in (FUNCTION_ROWS + EXTRA_ROWS).split(";")
    if entry.strip()
    for name, args in (entry.strip().split(":"),)
}
