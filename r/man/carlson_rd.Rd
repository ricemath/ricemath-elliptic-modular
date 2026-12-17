\name{carlson_rd}
\alias{carlson_rd}
\alias{carlson_rd_f32}
\title{carlson rd}
\usage{
carlson_rd(x, y, z)
carlson_rd_f32(x, y, z)
}
\arguments{
\item{x}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and above 0; x and y cannot both be 0.}
\item{y}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and above 0; x and y cannot both be 0.}
\item{z}{See the description. - x (double, none): Finite and at least 0.
- y (double, none): Finite and at least 0.
- z (double, none): Finite and above 0; x and y cannot both be 0.}
}
\description{
Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
