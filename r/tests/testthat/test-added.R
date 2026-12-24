# Given the reference rows of tests/data/ for the functions added late, when each row is run
# through the R function, then the result is within k * eps * scale of the oracle value (the
# tolerance of the Rust tests), and a row that the library rejects gives an R error.

data_dir <- normalizePath(file.path("..", "..", "..", "tests", "data"), mustWork = FALSE)
files <- c("gate_fidelity", "realignment", "choi_superop", "stinespring", "pure_concurrence",
           "bipartite_entropy", "gell_mann", "pauli_channels", "hs_jensen_shannon", "multipartite")
added <- c("average_gate_fidelity", "process_fidelity", "ccnr_norm", "realign",
           "choi_from_superoperator", "superoperator_from_choi", "trace_preserving_defect",
           "unital_defect", "complementary_channel", "stinespring_from_kraus",
           "kraus_from_stinespring", "concurrence_pure", "i_concurrence", "conditional_entropy",
           "mutual_information", "density_from_gell_mann", "gell_mann_vector",
           "generalized_amplitude_damping_kraus", "pauli_channel_kraus",
           "hilbert_schmidt_distance", "jensen_shannon_divergence", "partial_trace_multi",
           "permute_subsystems")

nums <- function(text) if (text == "-") numeric() else as.numeric(strsplit(text, ";", fixed = TRUE)[[1L]])
cplx <- function(v) complex(real = v[seq(1L, length(v) - 1L, 2L)], imaginary = v[seq(2L, length(v), 2L)])
# A row whose lengths do not fit a matrix cannot be written as an R argument: it is skipped.
unfit <- function() stop(structure(class = c("unfit", "error", "condition"),
                                   list(message = "row does not fit an R matrix", call = NULL)))
mk <- function(z, nr, nc = nr) {
  if (is.na(nr) || is.na(nc) || nr < 0 || nc < 0 || length(z) != nr * nc) unfit()
  matrix(z, nr, nc, byrow = TRUE)
}
blocks <- function(z, d) {
  if (is.na(d) || d < 1 || length(z) %% (d * d) != 0) unfit()
  lapply(seq_len(length(z) %/% (d * d)), function(i) mk(z[((i - 1L) * d * d + 1L):(i * d * d)], d))
}
flat_out <- function(x) {
  if (is.list(x)) return(unlist(lapply(x, flat_out)))
  if (is.complex(x)) return(ricemathqinfo:::.flat(x))
  as.numeric(x)
}

# Calls the R function with the arguments cut from one row.
run_row <- function(name, i, a) {
  z <- if (length(a) >= 2L) cplx(a) else complex()
  f <- get(name, asNamespace("ricemathqinfo"))
  switch(name,
    process_fidelity = , average_gate_fidelity =
      f(blocks(z[seq_len(i[2L])], i[1L]), mk(z[-seq_len(i[2L])], i[1L])),
    hilbert_schmidt_distance = , jensen_shannon_divergence =
      f(mk(z[seq_len(i[2L])], i[1L]), mk(z[-seq_len(i[2L])], i[1L])),
    ccnr_norm = , realign = , conditional_entropy = , mutual_information =
      f(mk(z, i[1L] * i[2L]), i[1L], i[2L]),
    choi_from_superoperator = , superoperator_from_choi = , trace_preserving_defect = ,
    unital_defect = f(mk(z, i[1L]^2)),
    complementary_channel = f(blocks(z[seq_len(i[3L])], i[1L]), mk(z[-seq_len(i[3L])], i[1L])),
    stinespring_from_kraus = f(blocks(z, i[1L])),
    kraus_from_stinespring = f(mk(z, length(z) %/% i[1L], i[1L]), i[1L], i[2L]),
    concurrence_pure = f(z),
    i_concurrence = f(z, i[1L], i[2L]),
    density_from_gell_mann = f(a, i[1L]),
    gell_mann_vector = f(mk(z, i[1L])),
    generalized_amplitude_damping_kraus = f(a[1L], a[2L]),
    pauli_channel_kraus = f(a[1L], a[2L], a[3L]),
    partial_trace_multi = , permute_subsystems = {
      n <- i[1L]
      dims <- i[2L:(1L + n)]
      f(mk(z, prod(dims)), dims, i[-seq_len(1L + n)])
    })
}

rows <- list()
for (file in files) {
  path <- file.path(data_dir, paste0(file, ".tsv"))
  for (line in readLines(path)) {
    if (startsWith(line, "#") || startsWith(line, "function")) next
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    if (f[1L] %in% added && f[2L] == "-") rows[[length(rows) + 1L]] <- f
  }
}

test_that("the reference rows are found for all 23 functions", {
  expect_true(length(rows) > 100L)
  expect_setequal(unique(vapply(rows, `[`, "", 1L)), added)
})

test_that("each reference row matches the oracle or is rejected", {
  eps <- 2^-52
  bad <- character()
  skipped <- 0L
  for (f in rows) {
    name <- f[1L]
    # The package sizes the output and work buffers itself, so those errors cannot occur.
    if (grepl(":(out|work)$", f[6L])) next
    i <- nums(f[4L])
    a <- nums(f[5L])
    got <- tryCatch(run_row(name, i, a), error = function(e) e)
    if (inherits(got, "unfit")) {
      skipped <- skipped + 1L
      next
    }
    if (f[6L] != "-") {
      if (!inherits(got, "error")) bad <- c(bad, paste("no error:", name, f[3L], f[4L], substr(f[5L], 1, 40), f[6L]))
      next
    }
    if (inherits(got, "error")) {
      bad <- c(bad, paste("error:", name, f[3L], conditionMessage(got)))
      next
    }
    want <- nums(f[7L])
    have <- flat_out(got)
    bound <- as.numeric(f[9L]) * eps * as.numeric(f[8L])
    if (length(have) != length(want) || any(abs(have - want) > bound)) {
      bad <- c(bad, paste("value:", name, f[3L]))
    }
  }
  expect_equal(head(bad, 10L), character())
  expect_lt(skipped, length(rows) %/% 4L)
})

test_that("a rejected input gives an error of class ricemathqinfo_error", {
  err <- tryCatch(pauli_channel_kraus(-1, 0, 0), error = function(e) e)
  expect_s3_class(err, "ricemathqinfo_error")
  expect_equal(err$kind, "invalid_input")
  err <- tryCatch(concurrence_pure(c(1, 0, 0)), error = function(e) e)
  expect_s3_class(err, "ricemathqinfo_error")
})
