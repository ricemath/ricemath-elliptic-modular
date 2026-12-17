\name{carlson_rg}
\alias{carlson_rg}
\alias{carlson_rg_f32}
\title{carlson rg}
\usage{
carlson_rg(x, y, z)
carlson_rg_f32(x, y, z)
}
\arguments{
\item{x}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.}
\item{y}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.}
\item{z}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.}
}
\description{
Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
