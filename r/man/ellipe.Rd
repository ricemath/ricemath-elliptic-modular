\name{ellipe}
\alias{ellipe}
\alias{ellipe_f32}
\title{ellipe}
\usage{
ellipe(m)
ellipe_f32(m)
}
\arguments{
\item{m}{See the description. - m (the parameter, no unit): a real number. It must be a finite number and not more than 1.}
}
\description{
Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: m is not finite or is more than 1. It can fail when the iteration does not settle.
}
\value{
A real number. It is pi/2 when m is 0 and 1 when m is 1.
}
