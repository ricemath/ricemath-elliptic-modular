Plan: pin libm, add tests edge_inputs/properties/api_names, fix faults found.
edge_inputs written; first fault: jacobi_sn(MAX,0.2)=NaN; fixing in src/jacobi.rs
properties/edge/api_names written; go fix done; now pins + report gaps + libm test + changelog
