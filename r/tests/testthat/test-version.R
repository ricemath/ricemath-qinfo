# Given the installed package, when qinfo_version() runs, then it returns the linked library version.
test_that("qinfo_version returns the C library version as one string", {
  value <- qinfo_version()
  expect_type(value, "character")
  expect_length(value, 1L)
  expect_identical(value, as.character(packageVersion("ricemathqinfo")))
  expect_identical(qinfo_version(), value)
  expect_error(qinfo_version(1), "unused argument")
})
