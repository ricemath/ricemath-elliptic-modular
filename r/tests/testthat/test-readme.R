test_that("the example of README.md prints the output that the page shows", {
  page <- readLines(file.path(root, "r", "README.md"))
  block <- function(language) {
    start <- which(page == paste0("```", language))
    start <- start[vapply(start, function(i) any(page[i + 1] == "library(ricemathelliptic)") ||
                            language == "text", TRUE)][1]
    end <- which(page == "```")
    page[(start + 1):(end[end > start][1] - 1)]
  }
  output <- capture.output(eval(parse(text = block("r")), new.env()))
  expect_identical(output, block("text"))
})
