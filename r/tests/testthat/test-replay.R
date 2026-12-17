# Given RICEMATH_QINFO_RESULTS is not set, when this file runs, then it is skipped with the reason.
# Given the results of the Rust core, when each f64 line is replayed through the package, then the
# status, the result bits and the detail field are the same.

hex_to_double <- function(h) {
  bytes <- as.raw(strtoi(substring(h, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
  readBin(rev(bytes), "double", endian = "little")
}
double_to_hex <- function(x) {
  vapply(x, function(v) paste(rev(as.character(writeBin(v, raw(), endian = "little"))),
                              collapse = ""), "")
}
split_list <- function(text) if (text == "-") character() else strsplit(text, ",", fixed = TRUE)[[1L]]

test_that("every f64 line of the Rust fixture results replays with the same status, bits and field", {
  path <- Sys.getenv("RICEMATH_QINFO_RESULTS", "")
  skip_if(path == "", "RICEMATH_QINFO_RESULTS is not set: no fixture results to replay")
  lines <- readLines(path)
  end <- grep("^END\t", lines)
  expect_length(end, 1L)
  count <- as.integer(sub("^END\\s+", "", lines[end]))
  rows <- strsplit(lines[seq_len(end - 1L)], "\t", fixed = TRUE)
  expect_equal(length(rows), count)
  seen <- character()
  differences <- character()
  for (row in rows) {
    expect_length(row, 9L)
    if (row[2L] != "f64") next
    name <- row[3L]
    seen <- union(seen, name)
    ints <- as.numeric(split_list(row[5L]))
    reals <- vapply(split_list(row[6L]), hex_to_double, 0)
    res <- ricemathqinfo:::.rq_call(name, ints, unname(reals))
    bits <- if (res$status == 0L && length(res$values)) {
      paste(double_to_hex(res$values), collapse = ",")
    } else {
      "-"
    }
    field <- if (nzchar(res$field)) res$field else "-"
    if (res$status != as.integer(row[7L]) || bits != row[8L] || field != row[9L]) {
      differences <- c(differences, sprintf("%s %s: status %d bits %s field %s", name, row[4L],
                                            res$status, bits, field))
    }
  }
  expect_equal(head(differences, 10L), character())
  expect_equal(length(seen), 31L)
})
