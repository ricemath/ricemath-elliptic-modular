source("reference_calls.R", local = TRUE)

lines <- strsplit(readLines(from_environment("RICEMATH_ELLIPTIC_C_REFERENCE")), " ")
reference <- setNames(lapply(lines, function(x) as.numeric(x[-1])), vapply(lines, `[`, "", 1))

# The numbers of a result, in the order in which the C program prints them.
flatten <- function(x) {
  if (is.list(x)) return(unlist(lapply(x, flatten), use.names = FALSE))
  if (is.complex(x)) return(c(Re(x), Im(x)))
  as.numeric(x)
}

test_that("each function of the header has an R function and a C result", {
  header <- readLines(file.path(root, "capi", "include", "ricemath_elliptic.h"))
  pattern <- "^[A-Za-z0-9_ ]+[ *]rm_elliptic_([a-z0-9_]+)\\(.*"
  names <- sub(pattern, "\\1", grep(pattern, header, value = TRUE))
  values <- setdiff(names, c("theta_q_max", "reduce_max_steps", "version",
                             "error_kind", "error_kind_name"))
  expect_gt(length(values), 100)
  expect_identical(setdiff(values, getNamespaceExports("ricemathelliptic")), character())
  expect_identical(setdiff(values, names(reference_calls)), character())
  expect_setequal(names(reference), names(reference_calls))
})

test_that("each function gives the result of the C library", {
  for (key in grep(":bad$", names(reference_calls), invert = TRUE, value = TRUE)) {
    expect_identical(reference[[key]][1], 0, label = key)
    expect_identical(flatten(reference_calls[[key]]()), reference[[key]][-1], label = key)
  }
})

test_that("each function raises an error for input that the C library rejects", {
  bad <- grep(":bad$", names(reference_calls), value = TRUE)
  # The C library accepts a NaN tau in automorphy_factor and returns NaN.
  accepted <- c("automorphy_factor:bad", "automorphy_factor_f32:bad")
  expect_identical(bad[vapply(reference[bad], `[`, 0, 1) == 0], accepted)
  for (key in setdiff(bad, accepted)) {
    error <- tryCatch(reference_calls[[key]](), elliptic_error = function(e) e)
    expect_true(inherits(error, "elliptic_error"), label = key)
    expect_identical(as.numeric(error$code), reference[[key]][1], label = key)
  }
})
