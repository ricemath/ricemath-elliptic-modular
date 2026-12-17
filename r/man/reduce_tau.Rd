\name{reduce_tau}
\alias{reduce_tau}
\alias{reduce_tau_f32}
\title{reduce tau}
\usage{
reduce_tau(tau)
reduce_tau_f32(tau)
}
\arguments{
\item{tau}{See the description. - tau (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.}
}
\description{
Moves tau to the point of the same family that is easiest to use. You need it when you want the small, standard point for tau and the matrix that gets there.

A name that ends in _f32 computes in single precision.

It fails with an elliptic_error when: tau is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.
}
\value{
A Reduced value. It holds the new tau, the whole numbers a, b, c and d of the matrix, and eta_root, a whole number from 0 to 23.
}
