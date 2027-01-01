source("reference_calls.R", local = TRUE)

lines <- strsplit(readLines(from_environment("RICEMATH_ELLIPTIC_C_REFERENCE")), " ")
reference <- setNames(lapply(lines, function(x) as.numeric(x[-1])), vapply(lines, `[`, "", 1))

# The numbers of a result, in the order in which the C program prints them.
flatten <- function(x) {
  if (is.list(x)) return(unlist(lapply(x, flatten), use.names = FALSE))
  if (is.complex(x)) return(c(Re(x), Im(x)))
  as.numeric(x)
}

# C form exclusions require a declared base; existing single precision forms stay checked.
deferred_form <- function(name, declared) {
  ending <- sub("^.*(_ratio|_i64|_f32)$", "\\1", name)
  base <- substr(name, 1, nchar(name) - nchar(ending))
  eligible <- ending %in% c("_ratio", "_i64") ||
    name %in% c("euler_factor_f32", "sato_tate_angle_f32")
  eligible && base %in% declared
}

# These four buffer adapters are separate from R's scalar API.
deferred_batches <- c("ellipe_batch", "ellipk_batch", "nome_batch", "parameter_from_nome_batch")
batch_reason <- "the other languages get the batch calls with a later task"
deferred_batch <- function(name, declared) {
  name %in% deferred_batches && sub("_batch$", "", name) %in% declared
}

test_that("batch exclusions name their scalar functions and documented reasons", {
  declared <- c("ellipe", "ellipk", "nome", "parameter_from_nome")
  page <- readLines(file.path(root, "r", "README.md"))
  for (name in deferred_batches) {
    expect_true(deferred_batch(name, declared), label = name)
    expect_false(deferred_batch(name, character()), label = name)
    expect_true(any(page == paste0("| `", name, "` | ", batch_reason, " |")), label = name)
  }
  for (name in c("ellipk", "ellipk_f32", "unknown_batch", "ellipk_batch_extra")) {
    expect_false(deferred_batch(name, declared), label = name)
  }
})

test_that("number form exclusions require their plain function", {
  declared <- c("ellipk", "euler_factor", "sato_tate_angle")
  for (name in c("ellipk_ratio", "ellipk_i64", "euler_factor_f32", "sato_tate_angle_f32")) {
    expect_true(deferred_form(name, declared), label = name)
    expect_false(deferred_form(name, character()), label = name)
  }
  for (name in c("ellipk", "ellipk_f32", "ellipk_ratio_extra", "unknown_ratio")) {
    expect_false(deferred_form(name, declared), label = name)
  }
})

test_that("each function of the header has an R function and a C result", {
  header <- readLines(file.path(root, "capi", "include", "ricemath_elliptic.h"))
  pattern <- "^[A-Za-z0-9_ ]+[ *]rm_elliptic_([a-z0-9_]+)\\(.*"
  names <- sub(pattern, "\\1", grep(pattern, header, value = TRUE))
  deferred <- vapply(names, deferred_form, logical(1), declared = names) |
    vapply(names, deferred_batch, logical(1), declared = names)
  coverage <- readLines(file.path(root, "docs", "language-coverage.md"))
  for (entry in c("*_ratio", "*_i64", "euler_factor_f32", "sato_tate_angle_f32")) {
    expect_true(any(coverage == paste0("| r | ", entry,
      " | The forms of this language come with its own task. |")), label = entry)
  }
  values <- setdiff(names[!deferred], c("theta_q_max", "reduce_max_steps", "version",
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
