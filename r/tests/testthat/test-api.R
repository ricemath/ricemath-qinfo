# Given a density matrix, when the R functions are called, then the results are the known values.
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
zero <- matrix(c(1, 0, 0, 0), 2L, 2L)
mixed <- diag(2L) / 2

test_that("entropy, purity and distance of simple states", {
  expect_equal(von_neumann_entropy(mixed), 1)
  expect_equal(purity(zero), 1)
  expect_equal(purity(mixed), 0.5)
  expect_equal(fidelity(zero, zero), 1)
  expect_equal(trace_distance(zero, diag(c(0, 1))), 1)
  expect_equal(shannon_entropy(c(0.5, 0.5)), 1)
})

test_that("a Bell state is maximally entangled", {
  expect_equal(concurrence(bell), 1)
  expect_equal(negativity(bell, 2L, 2L), 0.5)
  expect_equal(entanglement_of_formation(bell), 1)
  expect_equal(Re(partial_trace(bell, 2L, 2L, "A")), mixed)
  expect_equal(dim(kron(zero, mixed)), c(4L, 4L))
})

test_that("channels and the Bloch vector", {
  expect_equal(bloch_vector(zero), c(0, 0, 1))
  k <- qubit_channel_kraus("bit_flip", 0.25)
  expect_length(k, 2L)
  out <- apply_kraus(k, zero)
  expect_equal(Re(out[1L, 1L]), 0.75)
  expect_equal(Re(depolarize(zero, 1)), mixed)
})

# Given input the C library rejects, when a function is called, then the caller gets an error of
# class ricemathqinfo_error and the process does not stop.
test_that("rejected input gives an R error and R goes on", {
  err <- tryCatch(purity(matrix(c(1, 0, 0, 0, 0, 0, 0, 0, 0), 3L, 3L)[, 1:2]),
                  error = function(e) e)
  expect_s3_class(err, "error")
  err <- tryCatch(shannon_entropy(c(0.5, -0.5)), error = function(e) e)
  expect_s3_class(err, "ricemathqinfo_error")
  expect_true(err$status != 0L)
  expect_error(partial_trace(bell, 2L, 2L, "C"), "subsystem")
  res <- ricemathqinfo:::.rq_call("purity", 70, numeric())
  expect_true(res$status != 0L)
  expect_equal(purity(zero), 1)
})
