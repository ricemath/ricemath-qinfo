# Given the examples of r/README.md, when each example that calls library(ricemathqinfo) runs in order
# in one new environment, then every example runs without an error.
# Given r/README.md is missing, when this file runs, then the test fails.
# Blocks that only show a call (no library() line) and the install commands are left out.

test_that("the examples of r/README.md run in order in one new environment", {
  page <- testthat::test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  skip_if(!file.exists(page))
  lines <- readLines(page, warn = FALSE)
  open <- grep("^```r\\s*$", lines)
  close <- grep("^```\\s*$", lines)
  blocks <- lapply(open, function(s) {
    end <- close[close > s][1L]
    lines[(s + 1L):(end - 1L)]
  })
  examples <- Filter(function(b) any(grepl("^library\\(ricemathqinfo\\)", b)), blocks)
  expect_gt(length(examples), 0L)
  env <- new.env(parent = globalenv())
  for (i in seq_along(examples)) {
    code <- paste(examples[[i]], collapse = "\n")
    result <- tryCatch({
      capture.output(eval(parse(text = code), envir = env))
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(result, info = paste("example", i, "stopped:", result))
  }
})
