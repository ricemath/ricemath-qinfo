# R functions of the package. Each one flattens its R arguments, calls the C library through
# one .Call entry (rq_call) and turns the status into an R value or an R error.

#' Version of the linked C library
#' @export
qinfo_version <- function() .Call(rq_version)

# A complex matrix or vector as re, im pairs in row-major order.
.flat <- function(m) {
  v <- as.vector(t(m))
  c(rbind(Re(v), Im(v)))
}

# Row-major re, im pairs back to a complex matrix.
.mat <- function(x, nrow, ncol = nrow) {
  re <- x[seq(1L, length(x), by = 2L)]
  im <- x[seq(2L, length(x), by = 2L)]
  matrix(complex(real = re, imaginary = im), nrow, ncol, byrow = TRUE)
}

# The call that the replay test uses too: gives list(status, field, reason, values).
.rq_call <- function(name, ints, reals) {
  .Call(rq_call, as.character(name), as.numeric(ints), as.numeric(reals))
}

.kinds <- c("invalid_input", "no_value", "null_pointer", "panic", "unknown_error")

# Runs one function; an error of the library becomes an R error of class ricemathqinfo_error.
.run <- function(name, ints, reals) {
  res <- .rq_call(name, ints, reals)
  if (res$status != 0L) {
    kind <- res$status %% 256L
    kname <- if (kind >= 1L && kind <= 5L) .kinds[kind] else "unknown_error"
    msg <- paste0(name, ": ", kname, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                  if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(class = c("ricemathqinfo_error", "error", "condition"),
                   list(message = msg, call = sys.call(-1L), status = res$status,
                        kind = kname, field = res$field, reason = res$reason)))
  }
  res$values
}

.side <- function(x) {
  x <- toupper(as.character(x))
  if (length(x) != 1L || !x %in% c("A", "B")) stop("the subsystem must be \"A\" or \"B\"")
  match(x, c("A", "B")) - 1L
}

.dimof <- function(m) {
  if (!is.matrix(m) && !is.null(dim(m))) stop("expected a matrix")
  if (is.matrix(m)) nrow(m) else length(m)
}

#' @export
hermitian_eigenvalues <- function(a) .run("hermitian_eigenvalues", .dimof(a), .flat(a))

#' @export
hermitian_eigen <- function(a) {
  d <- .dimof(a)
  x <- .run("hermitian_eigen", d, .flat(a))
  list(values = x[seq_len(d)], vectors = .mat(x[-seq_len(d)], d))
}

#' @export
psd_sqrt <- function(a) {
  d <- .dimof(a)
  .mat(.run("psd_sqrt", d, .flat(a)), d)
}

#' @export
density_from_ket <- function(ket) {
  d <- length(ket)
  .mat(.run("density_from_ket", d, .flat(as.vector(ket))), d)
}

#' @export
purity <- function(rho) .run("purity", .dimof(rho), .flat(rho))

#' @export
kron <- function(a, b) {
  da <- .dimof(a)
  db <- .dimof(b)
  .mat(.run("kron", c(da, db), c(.flat(a), .flat(b))), da * db)
}

#' @export
partial_trace <- function(rho, da, db, keep = "A") {
  k <- .side(keep)
  n <- if (k == 0L) da else db
  .mat(.run("partial_trace", c(da, db, k), .flat(rho)), n)
}

#' @export
partial_transpose <- function(rho, da, db, which = "B") {
  .mat(.run("partial_transpose", c(da, db, .side(which)), .flat(rho)), da * db)
}

#' @export
negativity <- function(rho, da, db) .run("negativity", c(da, db), .flat(rho))

#' @export
log_negativity <- function(rho, da, db) .run("log_negativity", c(da, db), .flat(rho))

#' @export
shannon_entropy <- function(p) .run("shannon_entropy", 0, as.numeric(p))

#' @export
von_neumann_entropy <- function(rho) .run("von_neumann_entropy", .dimof(rho), .flat(rho))

#' @export
renyi_entropy <- function(rho, alpha) {
  .run("renyi_entropy", .dimof(rho), c(alpha, .flat(rho)))
}

#' @export
relative_entropy <- function(rho, sigma) {
  .run("relative_entropy", .dimof(rho), c(.flat(rho), .flat(sigma)))
}

#' @export
fidelity <- function(rho, sigma) .run("fidelity", .dimof(rho), c(.flat(rho), .flat(sigma)))

#' @export
trace_distance <- function(rho, sigma) {
  .run("trace_distance", .dimof(rho), c(.flat(rho), .flat(sigma)))
}

#' @export
bures_distance <- function(rho, sigma) {
  .run("bures_distance", .dimof(rho), c(.flat(rho), .flat(sigma)))
}

#' @export
concurrence <- function(rho) .run("concurrence", 0, .flat(rho))

#' @export
entanglement_of_formation <- function(rho) .run("entanglement_of_formation", 0, .flat(rho))

#' @export
bloch_vector <- function(rho) .run("bloch_vector", 0, .flat(rho))

#' @export
density_from_bloch <- function(r) .mat(.run("density_from_bloch", 0, as.numeric(r)), 2L)

#' @export
pauli_expectation <- function(paulis, rho) {
  codes <- match(toupper(as.character(paulis)), c("I", "X", "Y", "Z")) - 1L
  if (anyNA(codes)) stop("each Pauli must be one of I, X, Y, Z")
  .run("pauli_expectation", codes, .flat(rho))
}

.channels <- c("bit_flip", "phase_flip", "bit_phase_flip", "depolarizing", "amplitude_damping",
               "phase_damping")

.blocks <- function(x, d) {
  count <- as.integer(x[1L])
  lapply(seq_len(count), function(i) {
    from <- 2L + (i - 1L) * 2L * d * d
    .mat(x[from:(from + 2L * d * d - 1L)], d)
  })
}

#' @export
qubit_channel_kraus <- function(channel, p) {
  code <- match(channel, .channels) - 1L
  if (is.na(code)) stop("unknown channel: ", channel)
  .blocks(.run("qubit_channel_kraus", code, p), 2L)
}

#' @export
apply_kraus <- function(kraus, rho) {
  d <- .dimof(rho)
  .mat(.run("apply_kraus", d, c(unlist(lapply(kraus, .flat)), .flat(rho))), d)
}

#' @export
depolarize <- function(rho, p) {
  d <- .dimof(rho)
  .mat(.run("depolarize", d, c(p, .flat(rho))), d)
}

.kraus_flat <- function(kraus) unlist(lapply(kraus, .flat))

#' @export
choi_from_kraus <- function(kraus) {
  d <- nrow(kraus[[1L]])
  .mat(.run("choi_from_kraus", d, .kraus_flat(kraus)), d * d)
}

#' @export
superoperator_from_kraus <- function(kraus) {
  d <- nrow(kraus[[1L]])
  .mat(.run("superoperator_from_kraus", d, .kraus_flat(kraus)), d * d)
}

#' @export
ptm_from_kraus <- function(kraus, n_qubits) {
  dim2 <- 4^n_qubits
  x <- .run("ptm_from_kraus", n_qubits, .kraus_flat(kraus))
  matrix(x, dim2, dim2, byrow = TRUE)
}

#' @export
kraus_from_choi <- function(choi) {
  d <- as.integer(round(sqrt(nrow(choi))))
  .blocks(.run("kraus_from_choi", d, .flat(choi)), d)
}

#' @export
haar_state <- function(normals) {
  d <- length(normals) %/% 2L
  x <- .run("haar_state", d, as.numeric(normals))
  complex(real = x[seq(1L, length(x), 2L)], imaginary = x[seq(2L, length(x), 2L)])
}

#' @export
haar_unitary <- function(normals) {
  d <- as.integer(round(sqrt(length(normals) / 2)))
  .mat(.run("haar_unitary", d, as.numeric(normals)), d)
}

# Functions added from the C library: channel measures, representations, entanglement,
# entropies, distances and the Gell-Mann form. Entropies are in bits.

# Tag an R list of Kraus operators with its flat length for the C call.
.kraus_len <- function(kraus) length(.kraus_flat(kraus)) / 2

#' @export
process_fidelity <- function(kraus, target) {
  .run("process_fidelity", c(nrow(kraus[[1L]]), .kraus_len(kraus)),
       c(.kraus_flat(kraus), .flat(target)))
}

#' @export
average_gate_fidelity <- function(kraus, target) {
  .run("average_gate_fidelity", c(nrow(kraus[[1L]]), .kraus_len(kraus)),
       c(.kraus_flat(kraus), .flat(target)))
}

#' @export
ccnr_norm <- function(rho, da, db) .run("ccnr_norm", c(da, db), .flat(rho))

#' @export
realign <- function(rho, da, db) .mat(.run("realign", c(da, db), .flat(rho)), da * db)

#' @export
choi_from_superoperator <- function(superop) {
  d <- as.integer(round(sqrt(nrow(superop))))
  .mat(.run("choi_from_superoperator", d, .flat(superop)), d * d)
}

#' @export
superoperator_from_choi <- function(choi) {
  d <- as.integer(round(sqrt(nrow(choi))))
  .mat(.run("superoperator_from_choi", d, .flat(choi)), d * d)
}

#' @export
trace_preserving_defect <- function(choi) {
  .run("trace_preserving_defect", as.integer(round(sqrt(nrow(choi)))), .flat(choi))
}

#' @export
unital_defect <- function(choi) {
  .run("unital_defect", as.integer(round(sqrt(nrow(choi)))), .flat(choi))
}

#' @export
complementary_channel <- function(kraus, rho) {
  d <- nrow(kraus[[1L]])
  x <- .run("complementary_channel", c(d, .kraus_len(kraus)), c(.kraus_flat(kraus), .flat(rho)))
  n <- as.integer(x[1L])
  .mat(x[-1L], n)
}

# The dilation isometry: a (count * d) x d matrix with the Kraus operators stacked.
#' @export
stinespring_from_kraus <- function(kraus) {
  d <- nrow(kraus[[1L]])
  x <- .run("stinespring_from_kraus", d, .kraus_flat(kraus))
  .mat(x[-1L], as.integer(x[1L]) * d, d)
}

#' @export
kraus_from_stinespring <- function(v, d, n = nrow(v) %/% d) {
  .blocks(c(n, .run("kraus_from_stinespring", c(d, n), .flat(v))), d)
}

#' @export
concurrence_pure <- function(psi) .run("concurrence_pure", 0, .flat(as.vector(psi)))

#' @export
i_concurrence <- function(psi, da, db) .run("i_concurrence", c(da, db), .flat(as.vector(psi)))

#' @export
conditional_entropy <- function(rho, da, db) .run("conditional_entropy", c(da, db), .flat(rho))

#' @export
mutual_information <- function(rho, da, db) .run("mutual_information", c(da, db), .flat(rho))

#' @export
density_from_gell_mann <- function(r, d) {
  .mat(.run("density_from_gell_mann", d, as.numeric(r)), d)
}

#' @export
gell_mann_vector <- function(rho) .run("gell_mann_vector", .dimof(rho), .flat(rho))

#' @export
generalized_amplitude_damping_kraus <- function(gamma, p) {
  .blocks(.run("generalized_amplitude_damping_kraus", 0, c(gamma, p)), 2L)
}

#' @export
pauli_channel_kraus <- function(px, py, pz) {
  .blocks(.run("pauli_channel_kraus", 0, c(px, py, pz)), 2L)
}

#' @export
hilbert_schmidt_distance <- function(rho, sigma) {
  .run("hilbert_schmidt_distance", .dimof(rho), c(.flat(rho), .flat(sigma)))
}

#' @export
jensen_shannon_divergence <- function(rho, sigma) {
  .run("jensen_shannon_divergence", .dimof(rho), c(.flat(rho), .flat(sigma)))
}

#' @export
partial_trace_multi <- function(rho, dims, keep) {
  x <- .run("partial_trace_multi", c(length(dims), dims, length(keep), keep), .flat(rho))
  .mat(x[-1L], as.integer(x[1L]))
}

#' @export
permute_subsystems <- function(rho, dims, perm) {
  n <- prod(dims)
  x <- .run("permute_subsystems", c(length(dims), dims, length(perm), perm), .flat(rho))
  .mat(x[-1L], n)
}
