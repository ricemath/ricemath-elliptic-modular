\name{carlson_rj}
\alias{carlson_rj}
\alias{carlson_rj_f32}
\title{carlson rj}
\usage{
carlson_rj(x, y, z, p)
carlson_rj_f32(x, y, z, p)
}
\arguments{
\item{x}{See the description. - x (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.
- p (double, none): Finite and above 0.}
\item{y}{See the description. - x (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.
- p (double, none): Finite and above 0.}
\item{z}{See the description. - x (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.
- p (double, none): Finite and above 0.}
\item{p}{See the description. - x (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and at least 0.
- p (double, none): Finite and above 0.}
}
\description{
Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
