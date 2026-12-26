\name{curve_point_count_work_len}
\alias{curve_point_count_work_len}
\title{curve_point_count_work_len}
\usage{
curve_point_count_work_len(p)
}
\arguments{
\item{p}{p, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.}
}
\description{
Gives the number of 64-bit values of work memory that the point count needs for the prime p. The R functions allocate this memory for you.

It fails with an elliptic_error when: It does not fail.
}
\value{
A real number that holds a whole number.
}
