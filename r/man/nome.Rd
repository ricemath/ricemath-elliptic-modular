\name{nome}
\alias{nome}
\alias{nome_f32}
\title{nome}
\usage{
nome(m)
nome_f32(m)
}
\arguments{
\item{m}{See the description. - m (the parameter, no unit): a real number from 0 to 1, including both.}
}
\description{
Turns the parameter m into the nome q. You need it when you know m and must call a theta function.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: m is not a number from 0 to 1.
}
\value{
A real number q from 0 to 1. The ends 0 and 1 give 0 and 1.
}
