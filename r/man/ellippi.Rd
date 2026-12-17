\name{ellippi}
\alias{ellippi}
\alias{ellippi_f32}
\title{ellippi}
\usage{
ellippi(n, m)
ellippi_f32(n, m)
}
\arguments{
\item{n}{See the description. - n (double, none): Finite and below 1.
- m (double, none): Finite and below 1.}
\item{m}{See the description. - n (double, none): Finite and below 1.
- m (double, none): Finite and below 1.}
}
\description{
Gives the third-kind elliptic integral over a complete quarter period.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: An input violates these limits; reduction or a series fails, or the result is not finite.
}
\value{
The value of the integral. No unit.
}
