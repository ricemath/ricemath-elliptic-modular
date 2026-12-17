# One R function for each function of the C library. A name that ends in _f32 computes in single precision.

.real <- function(x, name) {
  if (!is.numeric(x) || length(x) != 1L) stop(name, " must be one number", call. = FALSE)
  as.double(x)
}

.cplx <- function(x, name) {
  if (!(is.numeric(x) || is.complex(x)) || length(x) != 1L) {
    stop(name, " must be one complex number", call. = FALSE)
  }
  as.complex(x)
}

.reduced <- function(x, name) {
  keys <- c("tau", "a", "b", "c", "d", "eta_root")
  if (!is.list(x) || !all(keys %in% names(x))) {
    stop(name, " must be a result of reduce_tau()", call. = FALSE)
  }
  x <- x[keys]
  x$tau <- .cplx(x$tau, "tau of r")
  for (key in keys[-1]) x[[key]] <- .real(x[[key]], paste(key, "of r"))
  x
}

.check <- function(result) {
  if (!inherits(result, "rm_elliptic_failure")) {
    return(result)
  }
  message <- result$kind
  if (nzchar(result$field)) message <- paste0(message, ": ", result$field)
  if (nzchar(result$reason)) message <- paste0(message, ": ", result$reason)
  stop(structure(
    class = c(paste0("elliptic_", result$kind), "elliptic_error", "error", "condition"),
    list(message = message, call = NULL, code = result$code, kind = result$kind,
         field = result$field, reason = result$reason)
  ))
}

theta_q_max <- function() .Call(w_theta_q_max)

reduce_max_steps <- function() .Call(w_reduce_max_steps)

library_version <- function() .Call(w_version)

ellipk <- function(m) {
  .check(.Call(w_ellipk, .real(m, "m")))
}

ellipk_f32 <- function(m) {
  .check(.Call(w_ellipk_f32, .real(m, "m")))
}

ellipe <- function(m) {
  .check(.Call(w_ellipe, .real(m, "m")))
}

ellipe_f32 <- function(m) {
  .check(.Call(w_ellipe_f32, .real(m, "m")))
}

nome <- function(m) {
  .check(.Call(w_nome, .real(m, "m")))
}

nome_f32 <- function(m) {
  .check(.Call(w_nome_f32, .real(m, "m")))
}

parameter_from_nome <- function(q) {
  .check(.Call(w_parameter_from_nome, .real(q, "q")))
}

parameter_from_nome_f32 <- function(q) {
  .check(.Call(w_parameter_from_nome_f32, .real(q, "q")))
}

jacobi_sn <- function(u, m) {
  .check(.Call(w_jacobi_sn, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_f32 <- function(u, m) {
  .check(.Call(w_jacobi_sn_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_cn <- function(u, m) {
  .check(.Call(w_jacobi_cn, .real(u, "u"), .real(m, "m")))
}

jacobi_cn_f32 <- function(u, m) {
  .check(.Call(w_jacobi_cn_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_dn <- function(u, m) {
  .check(.Call(w_jacobi_dn, .real(u, "u"), .real(m, "m")))
}

jacobi_dn_f32 <- function(u, m) {
  .check(.Call(w_jacobi_dn_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_am <- function(u, m) {
  .check(.Call(w_jacobi_am, .real(u, "u"), .real(m, "m")))
}

jacobi_am_f32 <- function(u, m) {
  .check(.Call(w_jacobi_am_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_cn_dn <- function(u, m) {
  .check(.Call(w_jacobi_sn_cn_dn, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_cn_dn_f32 <- function(u, m) {
  .check(.Call(w_jacobi_sn_cn_dn_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_complex <- function(z, m) {
  .check(.Call(w_jacobi_sn_complex, .cplx(z, "z"), .real(m, "m")))
}

jacobi_sn_complex_f32 <- function(z, m) {
  .check(.Call(w_jacobi_sn_complex_f32, .cplx(z, "z"), .real(m, "m")))
}

jacobi_cn_complex <- function(z, m) {
  .check(.Call(w_jacobi_cn_complex, .cplx(z, "z"), .real(m, "m")))
}

jacobi_cn_complex_f32 <- function(z, m) {
  .check(.Call(w_jacobi_cn_complex_f32, .cplx(z, "z"), .real(m, "m")))
}

jacobi_dn_complex <- function(z, m) {
  .check(.Call(w_jacobi_dn_complex, .cplx(z, "z"), .real(m, "m")))
}

jacobi_dn_complex_f32 <- function(z, m) {
  .check(.Call(w_jacobi_dn_complex_f32, .cplx(z, "z"), .real(m, "m")))
}

jacobi_sn_cn_dn_complex <- function(z, m) {
  .check(.Call(w_jacobi_sn_cn_dn_complex, .cplx(z, "z"), .real(m, "m")))
}

jacobi_sn_cn_dn_complex_f32 <- function(z, m) {
  .check(.Call(w_jacobi_sn_cn_dn_complex_f32, .cplx(z, "z"), .real(m, "m")))
}

theta1 <- function(z, q) {
  .check(.Call(w_theta1, .cplx(z, "z"), .cplx(q, "q")))
}

theta1_f32 <- function(z, q) {
  .check(.Call(w_theta1_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta2 <- function(z, q) {
  .check(.Call(w_theta2, .cplx(z, "z"), .cplx(q, "q")))
}

theta2_f32 <- function(z, q) {
  .check(.Call(w_theta2_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta3 <- function(z, q) {
  .check(.Call(w_theta3, .cplx(z, "z"), .cplx(q, "q")))
}

theta3_f32 <- function(z, q) {
  .check(.Call(w_theta3_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta4 <- function(z, q) {
  .check(.Call(w_theta4, .cplx(z, "z"), .cplx(q, "q")))
}

theta4_f32 <- function(z, q) {
  .check(.Call(w_theta4_f32, .cplx(z, "z"), .cplx(q, "q")))
}

dedekind_eta <- function(tau) {
  .check(.Call(w_dedekind_eta, .cplx(tau, "tau")))
}

dedekind_eta_f32 <- function(tau) {
  .check(.Call(w_dedekind_eta_f32, .cplx(tau, "tau")))
}

eisenstein_e2 <- function(tau) {
  .check(.Call(w_eisenstein_e2, .cplx(tau, "tau")))
}

eisenstein_e2_f32 <- function(tau) {
  .check(.Call(w_eisenstein_e2_f32, .cplx(tau, "tau")))
}

eisenstein_e4 <- function(tau) {
  .check(.Call(w_eisenstein_e4, .cplx(tau, "tau")))
}

eisenstein_e4_f32 <- function(tau) {
  .check(.Call(w_eisenstein_e4_f32, .cplx(tau, "tau")))
}

eisenstein_e6 <- function(tau) {
  .check(.Call(w_eisenstein_e6, .cplx(tau, "tau")))
}

eisenstein_e6_f32 <- function(tau) {
  .check(.Call(w_eisenstein_e6_f32, .cplx(tau, "tau")))
}

modular_discriminant <- function(tau) {
  .check(.Call(w_modular_discriminant, .cplx(tau, "tau")))
}

modular_discriminant_f32 <- function(tau) {
  .check(.Call(w_modular_discriminant_f32, .cplx(tau, "tau")))
}

klein_j <- function(tau) {
  .check(.Call(w_klein_j, .cplx(tau, "tau")))
}

klein_j_f32 <- function(tau) {
  .check(.Call(w_klein_j_f32, .cplx(tau, "tau")))
}

weierstrass_g2 <- function(tau) {
  .check(.Call(w_weierstrass_g2, .cplx(tau, "tau")))
}

weierstrass_g2_f32 <- function(tau) {
  .check(.Call(w_weierstrass_g2_f32, .cplx(tau, "tau")))
}

weierstrass_g3 <- function(tau) {
  .check(.Call(w_weierstrass_g3, .cplx(tau, "tau")))
}

weierstrass_g3_f32 <- function(tau) {
  .check(.Call(w_weierstrass_g3_f32, .cplx(tau, "tau")))
}

weierstrass_p <- function(z, tau) {
  .check(.Call(w_weierstrass_p, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_p_f32 <- function(z, tau) {
  .check(.Call(w_weierstrass_p_f32, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_p_prime <- function(z, tau) {
  .check(.Call(w_weierstrass_p_prime, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_p_prime_f32 <- function(z, tau) {
  .check(.Call(w_weierstrass_p_prime_f32, .cplx(z, "z"), .cplx(tau, "tau")))
}

reduce_tau <- function(tau) {
  .check(.Call(w_reduce_tau, .cplx(tau, "tau")))
}

reduce_tau_f32 <- function(tau) {
  .check(.Call(w_reduce_tau_f32, .cplx(tau, "tau")))
}

automorphy_factor <- function(r, tau) {
  .check(.Call(w_automorphy_factor, .reduced(r, "r"), .cplx(tau, "tau")))
}

automorphy_factor_f32 <- function(r, tau) {
  .check(.Call(w_automorphy_factor_f32, .reduced(r, "r"), .cplx(tau, "tau")))
}

carlson_rf <- function(x, y, z) {
  .check(.Call(w_carlson_rf, .real(x, "x"), .real(y, "y"), .real(z, "z")))
}

carlson_rf_f32 <- function(x, y, z) {
  .check(.Call(w_carlson_rf_f32, .real(x, "x"), .real(y, "y"), .real(z, "z")))
}

carlson_rd <- function(x, y, z) {
  .check(.Call(w_carlson_rd, .real(x, "x"), .real(y, "y"), .real(z, "z")))
}

carlson_rd_f32 <- function(x, y, z) {
  .check(.Call(w_carlson_rd_f32, .real(x, "x"), .real(y, "y"), .real(z, "z")))
}

carlson_rc <- function(x, y) {
  .check(.Call(w_carlson_rc, .real(x, "x"), .real(y, "y")))
}

carlson_rc_f32 <- function(x, y) {
  .check(.Call(w_carlson_rc_f32, .real(x, "x"), .real(y, "y")))
}

ellipf <- function(phi, m) {
  .check(.Call(w_ellipf, .real(phi, "phi"), .real(m, "m")))
}

ellipf_f32 <- function(phi, m) {
  .check(.Call(w_ellipf_f32, .real(phi, "phi"), .real(m, "m")))
}

ellipe_incomplete <- function(phi, m) {
  .check(.Call(w_ellipe_incomplete, .real(phi, "phi"), .real(m, "m")))
}

ellipe_incomplete_f32 <- function(phi, m) {
  .check(.Call(w_ellipe_incomplete_f32, .real(phi, "phi"), .real(m, "m")))
}

carlson_rj <- function(x, y, z, p) {
  .check(.Call(w_carlson_rj, .real(x, "x"), .real(y, "y"), .real(z, "z"), .real(p, "p")))
}

carlson_rj_f32 <- function(x, y, z, p) {
  .check(.Call(w_carlson_rj_f32, .real(x, "x"), .real(y, "y"), .real(z, "z"), .real(p, "p")))
}

carlson_rg <- function(x, y, z) {
  .check(.Call(w_carlson_rg, .real(x, "x"), .real(y, "y"), .real(z, "z")))
}

carlson_rg_f32 <- function(x, y, z) {
  .check(.Call(w_carlson_rg_f32, .real(x, "x"), .real(y, "y"), .real(z, "z")))
}

ellippi <- function(n, m) {
  .check(.Call(w_ellippi, .real(n, "n"), .real(m, "m")))
}

ellippi_f32 <- function(n, m) {
  .check(.Call(w_ellippi_f32, .real(n, "n"), .real(m, "m")))
}

ellippi_incomplete <- function(n, phi, m) {
  .check(.Call(w_ellippi_incomplete, .real(n, "n"), .real(phi, "phi"), .real(m, "m")))
}

ellippi_incomplete_f32 <- function(n, phi, m) {
  .check(.Call(w_ellippi_incomplete_f32, .real(n, "n"), .real(phi, "phi"), .real(m, "m")))
}

jacobi_sn_cn_dn_any_m <- function(u, m) {
  .check(.Call(w_jacobi_sn_cn_dn_any_m, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_cn_dn_any_m_f32 <- function(u, m) {
  .check(.Call(w_jacobi_sn_cn_dn_any_m_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_any_m <- function(u, m) {
  .check(.Call(w_jacobi_sn_any_m, .real(u, "u"), .real(m, "m")))
}

jacobi_sn_any_m_f32 <- function(u, m) {
  .check(.Call(w_jacobi_sn_any_m_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_cn_any_m <- function(u, m) {
  .check(.Call(w_jacobi_cn_any_m, .real(u, "u"), .real(m, "m")))
}

jacobi_cn_any_m_f32 <- function(u, m) {
  .check(.Call(w_jacobi_cn_any_m_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_dn_any_m <- function(u, m) {
  .check(.Call(w_jacobi_dn_any_m, .real(u, "u"), .real(m, "m")))
}

jacobi_dn_any_m_f32 <- function(u, m) {
  .check(.Call(w_jacobi_dn_any_m_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_arcsn <- function(x, m) {
  .check(.Call(w_jacobi_arcsn, .real(x, "x"), .real(m, "m")))
}

jacobi_arcsn_f32 <- function(x, m) {
  .check(.Call(w_jacobi_arcsn_f32, .real(x, "x"), .real(m, "m")))
}

jacobi_arccn <- function(x, m) {
  .check(.Call(w_jacobi_arccn, .real(x, "x"), .real(m, "m")))
}

jacobi_arccn_f32 <- function(x, m) {
  .check(.Call(w_jacobi_arccn_f32, .real(x, "x"), .real(m, "m")))
}

jacobi_arcdn <- function(x, m) {
  .check(.Call(w_jacobi_arcdn, .real(x, "x"), .real(m, "m")))
}

jacobi_arcdn_f32 <- function(x, m) {
  .check(.Call(w_jacobi_arcdn_f32, .real(x, "x"), .real(m, "m")))
}

jacobi_epsilon <- function(u, m) {
  .check(.Call(w_jacobi_epsilon, .real(u, "u"), .real(m, "m")))
}

jacobi_epsilon_f32 <- function(u, m) {
  .check(.Call(w_jacobi_epsilon_f32, .real(u, "u"), .real(m, "m")))
}

jacobi_zeta <- function(u, m) {
  .check(.Call(w_jacobi_zeta, .real(u, "u"), .real(m, "m")))
}

jacobi_zeta_f32 <- function(u, m) {
  .check(.Call(w_jacobi_zeta_f32, .real(u, "u"), .real(m, "m")))
}

theta1_prime <- function(z, q) {
  .check(.Call(w_theta1_prime, .cplx(z, "z"), .cplx(q, "q")))
}

theta1_prime_f32 <- function(z, q) {
  .check(.Call(w_theta1_prime_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta2_prime <- function(z, q) {
  .check(.Call(w_theta2_prime, .cplx(z, "z"), .cplx(q, "q")))
}

theta2_prime_f32 <- function(z, q) {
  .check(.Call(w_theta2_prime_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta3_prime <- function(z, q) {
  .check(.Call(w_theta3_prime, .cplx(z, "z"), .cplx(q, "q")))
}

theta3_prime_f32 <- function(z, q) {
  .check(.Call(w_theta3_prime_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta4_prime <- function(z, q) {
  .check(.Call(w_theta4_prime, .cplx(z, "z"), .cplx(q, "q")))
}

theta4_prime_f32 <- function(z, q) {
  .check(.Call(w_theta4_prime_f32, .cplx(z, "z"), .cplx(q, "q")))
}

theta_tau <- function(z, tau) {
  .check(.Call(w_theta_tau, .cplx(z, "z"), .cplx(tau, "tau")))
}

theta_tau_f32 <- function(z, tau) {
  .check(.Call(w_theta_tau_f32, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_zeta <- function(z, tau) {
  .check(.Call(w_weierstrass_zeta, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_zeta_f32 <- function(z, tau) {
  .check(.Call(w_weierstrass_zeta_f32, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_sigma <- function(z, tau) {
  .check(.Call(w_weierstrass_sigma, .cplx(z, "z"), .cplx(tau, "tau")))
}

weierstrass_sigma_f32 <- function(z, tau) {
  .check(.Call(w_weierstrass_sigma_f32, .cplx(z, "z"), .cplx(tau, "tau")))
}
