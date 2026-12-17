\name{carlson_rc}
\alias{carlson_rc}
\alias{carlson_rc_f32}
\title{carlson rc}
\usage{
carlson_rc(x, y)
carlson_rc_f32(x, y)
}
\arguments{
\item{x}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and not 0; negative y selects the Cauchy principal value.}
\item{y}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and not 0; negative y selects the Cauchy principal value.}
}
\description{
Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
