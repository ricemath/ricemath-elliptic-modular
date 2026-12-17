test_that("an error names its kind, field and reason, and R goes on", {
  error <- tryCatch(ellipk(2), elliptic_error = function(e) e)
  expect_s3_class(error, "elliptic_invalid_input")
  expect_identical(error$field, "m")
  expect_true(nzchar(error$reason))
  expect_error(ellipk(1), class = "elliptic_no_value")
  expect_error(theta3(0, 0.7), class = "elliptic_unsupported")
  expect_error(ellipk(NA_real_), class = "elliptic_invalid_input")
  expect_equal(ellipk(0), pi / 2)
})

test_that("an argument of the wrong shape is an R error", {
  expect_error(ellipk("a"), "one number")
  expect_error(ellipk(c(0.1, 0.2)), "one number")
  expect_error(ellipk(numeric()), "one number")
  expect_error(klein_j("i"), "one complex number")
  expect_error(automorphy_factor(list(), 1i), "reduce_tau")
})

test_that("the limits and the version come from the C library", {
  expect_identical(theta_q_max(), 0.6)
  expect_identical(reduce_max_steps(), 1000)
  expect_match(library_version(), "^[0-9]+\\.[0-9]+")
})
