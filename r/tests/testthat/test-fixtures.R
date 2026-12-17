replay <- function(file, suffix, eps) {
  rows <- read_fixture(file)
  expect_gt(nrow(rows), 1000)
  failures <- character()
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    f <- get(paste0(row$`function`, suffix), envir = asNamespace("ricemathelliptic"))
    args <- list(argument(row$a, row$a_im))
    if (row$b != "-") args <- c(args, list(argument(row$b, row$b_im)))
    got <- tryCatch(do.call(f, args), elliptic_error = function(e) e)
    if (row$error != "-") {
      expected <- strsplit(row$error, ":")[[1]]
      kind <- c(NoValue = "no_value", InvalidInput = "invalid_input",
                Unsupported = "unsupported")[[expected[1]]]
      ok <- inherits(got, paste0("elliptic_", kind)) &&
        (length(expected) == 1L || got$field == expected[2])
    } else {
      want <- complex(real = number(row$o), imaginary = number(row$o_im))
      ok <- !inherits(got, "elliptic_error") &&
        Mod(got - want) <= number(row$k) * eps * number(row$scale)
    }
    if (!isTRUE(ok)) failures <- c(failures, paste(file, "row", i, row$`function`))
  }
  expect_identical(failures, character())
}

test_that("the f64 functions agree with the fixtures", {
  replay("values.tsv", "", 2^-52)
})

test_that("the f32 functions agree with the fixtures", {
  replay("values_f32.tsv", "_f32", 2^-23)
})

replay_reduce <- function(file, f, eps) {
  rows <- read_fixture(file)
  expect_gt(nrow(rows), 30)
  failures <- character()
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    got <- tryCatch(f(argument(row$tau, row$tau_im)), elliptic_error = function(e) e)
    if (row$error != "-") {
      ok <- inherits(got, "elliptic_error")
    } else if (row$exact == "1") {
      matrix <- as.numeric(c(row$a, row$b, row$c, row$d, row$r))
      want <- complex(real = number(row$t), imaginary = number(row$t_im))
      ok <- identical(c(got$a, got$b, got$c, got$d, as.numeric(got$eta_root)), matrix) &&
        Mod(got$tau - want) <= number(row$k) * eps * number(row$scale)
    } else {
      ok <- got$a * got$d - got$b * got$c == 1
    }
    if (!isTRUE(ok)) failures <- c(failures, paste(file, "row", i))
  }
  expect_identical(failures, character())
}

test_that("reduce_tau agrees with the fixtures", {
  replay_reduce("reduce.tsv", reduce_tau, 2^-52)
  replay_reduce("reduce_f32.tsv", reduce_tau_f32, 2^-23)
})
