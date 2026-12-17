from_environment <- function(name) {
  value <- Sys.getenv(name)
  if (!nzchar(value)) stop(name, " is not set; run the tests with tools/gate.sh")
  value
}

root <- from_environment("RICEMATH_ELLIPTIC_ROOT")

read_fixture <- function(name) {
  read.delim(file.path(root, "tests", "fixtures", name), comment.char = "#",
             colClasses = "character", quote = "")
}

# The number of a fixture field; '-' is an absent imaginary part.
number <- function(text) if (text == "-") 0 else as.numeric(text)

argument <- function(re, im) {
  if (im == "-") number(re) else complex(real = number(re), imaginary = number(im))
}
