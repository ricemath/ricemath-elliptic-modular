\name{theta_tau}
\alias{theta_tau}
\alias{theta_tau_f32}
\title{theta tau}
\usage{
theta_tau(z, tau)
theta_tau_f32(z, tau)
}
\arguments{
\item{z}{See the description. - z (rm_elliptic_complex, none): Both parts finite.
- tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
\item{tau}{See the description. - z (rm_elliptic_complex, none): Both parts finite.
- tau (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.}
}
\description{
Gives all four theta values from the point tau. Use it when the nome is too large for the functions that take q directly.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
Fields theta1, theta2, theta3 and theta4 hold the four values. Each is a complex number with real part re and imaginary part im. No unit.
}
