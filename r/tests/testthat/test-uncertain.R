# A small test class of the S3 class `uncertain`: a nominal value and coefficients over unit sources.
.next_source <- 0
meas <- function(nominal, std_dev = 0, terms = NULL) {
  if (is.null(terms)) {
    terms <- numeric()
    if (std_dev != 0) {
      .next_source <<- .next_source + 1
      terms <- setNames(std_dev, as.character(.next_source))
    }
  }
  structure(list(nominal = nominal, std_dev = sqrt(sum(terms^2)), terms = terms), class = "uncertain")
}
Ops.uncertain <- function(e1, e2) {
  a <- if (inherits(e1, "uncertain")) e1 else meas(e1)
  b <- if (inherits(e2, "uncertain")) e2 else meas(e2)
  if (.Generic == "*") {
    k <- if (inherits(e1, "uncertain")) e2 else e1
    u <- if (inherits(e1, "uncertain")) e1 else e2
    return(meas(u$nominal * k, terms = u$terms * k))
  }
  sign <- if (.Generic == "+") 1 else -1
  terms <- a$terms
  for (key in names(b$terms)) {
    old <- if (key %in% names(terms)) terms[[key]] else 0
    terms[key] <- old + sign * b$terms[[key]]
  }
  meas(if (sign > 0) a$nominal + b$nominal else a$nominal - b$nominal, terms = terms)
}
registerS3method("Ops", "uncertain", Ops.uncertain)

test_that("reference rows replay in R with the bits of the plain value", {
  path <- file.path(Sys.getenv("RICEMATH_ELLIPTIC_ROOT"), "tests/data/uncertain_reference.tsv")
  skip_if_not(file.exists(path), "no reference file")
  lines <- grep("^(#|jacobi_|$)", readLines(path), invert = TRUE, value = TRUE)
  expect_gte(length(lines), 40)
  sd <- c(0.002, 0.004, 0.006, 0.008)
  for (line in lines) {
    cols <- strsplit(line, "\t")[[1]]
    args <- suppressWarnings(as.numeric(cols[2:5])); args <- args[!is.na(args)]
    grads <- suppressWarnings(as.numeric(cols[6:9])); grads <- grads[!is.na(grads)]
    f <- get(cols[1])
    inputs <- lapply(seq_along(args), function(i) meas(args[i], sd[i]))
    got <- suppressWarnings(do.call(f, inputs))
    want <- sqrt(sum((grads * sd[seq_along(grads)])^2))
    expect_identical(got$nominal, do.call(f, as.list(args)), info = line)
    expect_lte(abs(got$std_dev - want), 1e-9 * want)
  }
})

test_that("the plain call does not change", {
  expect_equal(ellipk(0.5), 1.8540746773013717, tolerance = 1e-15)
  expect_error(ellipk("a"), "one number")
  expect_error(ellipk(2), class = "elliptic_invalid_input")
  expect_error(ellipk(structure(list(), class = "other")), "one number")
})

test_that("the same input in two calls keeps the correlation", {
  x <- meas(0.4, 0.01)
  expect_identical((ellipk(x) - ellipk(x))$std_dev, 0)
  expect_gt((ellipk(x) - ellipk(meas(0.4, 0.01)))$std_dev, 0)
  both <- carlson_rf(x, x, 1)
  apart <- carlson_rf(x, meas(0.4, 0.01), 1)
  expect_false(isTRUE(all.equal(both$std_dev, apart$std_dev)))
})

test_that("near_limit is a warning that names the input", {
  w <- tryCatch(ellipk(meas(0.99, 0.01)), warning = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_identical(w$input, "m")
  r <- suppressWarnings(ellipk(meas(0.99, 0.01)))
  expect_identical(r$nominal, ellipk(0.99))
  expect_no_warning(ellipk(meas(0.2, 0.01)))
})

test_that("a bad std_dev and a nominal value out of range are errors", {
  for (bad in c(-0.1, Inf, NaN)) {
    x <- meas(0.4, 0.01)
    x$std_dev <- bad
    expect_error(ellipk(x), "std_dev", class = "elliptic_bad_std_dev")
  }
  expect_error(ellipk(meas(2, 0.01)), class = "elliptic_invalid_input")
})

test_that("a result with more than one field has an uncertain value in each field", {
  r <- jacobi_sn_cn_dn(meas(0.3, 0.01), meas(0.5, 0.01))
  expect_s3_class(r, "elliptic_uncertain_result")
  expect_length(r$unavailable, 0)
  expect_gt(r$sn$std_dev, 0)
  expect_gt(r$dn$std_dev, 0)
  expect_output(print(r), "unavailable|sn:")
})
