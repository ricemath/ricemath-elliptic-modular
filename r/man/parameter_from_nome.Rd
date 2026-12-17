\name{parameter_from_nome}
\alias{parameter_from_nome}
\alias{parameter_from_nome_f32}
\title{parameter from nome}
\usage{
parameter_from_nome(q)
parameter_from_nome_f32(q)
}
\arguments{
\item{q}{See the description. - q (the nome, no unit): a real number from 0 to 1, including both.}
}
\description{
Turns the nome q back into the parameter m. You need it when you know q and must call a Jacobi function.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: q is not a number from 0 to 1. It can fail when the iteration does not settle.
}
\value{
A real number m from 0 to 1.
}
