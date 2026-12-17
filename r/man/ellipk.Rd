\name{ellipk}
\alias{ellipk}
\alias{ellipk_f32}
\title{ellipk}
\usage{
ellipk(m)
ellipk_f32(m)
}
\arguments{
\item{m}{See the description. - m (the parameter, no unit): a real number. It must be a finite number and not more than 1.}
}
\description{
Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: m is not finite or is more than 1. It also fails at m = 1, where the value is infinite. It can fail when the iteration does not settle.
}
\value{
A real number greater than 0. It is pi/2 when m is 0.
}
