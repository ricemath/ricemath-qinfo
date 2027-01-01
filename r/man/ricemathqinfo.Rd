\name{ricemathqinfo}
\alias{ricemathqinfo}
\alias{ricemathqinfo-package}
\alias{qinfo_version}
\alias{hermitian_eigenvalues}
\alias{hermitian_eigen}
\alias{psd_sqrt}
\alias{density_from_ket}
\alias{purity}
\alias{kron}
\alias{partial_trace}
\alias{partial_transpose}
\alias{negativity}
\alias{log_negativity}
\alias{shannon_entropy}
\alias{von_neumann_entropy}
\alias{renyi_entropy}
\alias{relative_entropy}
\alias{fidelity}
\alias{trace_distance}
\alias{bures_distance}
\alias{concurrence}
\alias{entanglement_of_formation}
\alias{bloch_vector}
\alias{density_from_bloch}
\alias{pauli_expectation}
\alias{qubit_channel_kraus}
\alias{apply_kraus}
\alias{depolarize}
\alias{choi_from_kraus}
\alias{superoperator_from_kraus}
\alias{ptm_from_kraus}
\alias{kraus_from_choi}
\alias{haar_state}
\alias{haar_unitary}
\title{Quantum information functions}
\description{
  Entropies, distances, entanglement measures, quantum channels and Haar-random states
  for density matrices. Each function calls the RiceMath qinfo C library.
  A density matrix is a square R matrix of complex numbers.
  When the library rejects an input, the function stops with an error of class
  \code{ricemathqinfo_error} that has the fields \code{status}, \code{kind},
  \code{field} and \code{reason}.
}
\usage{
qinfo_version()
hermitian_eigenvalues(a)
hermitian_eigen(a)
psd_sqrt(a)
density_from_ket(ket)
purity(rho)
kron(a, b)
partial_trace(rho, da, db, keep = "A")
partial_transpose(rho, da, db, which = "B")
negativity(rho, da, db)
log_negativity(rho, da, db)
shannon_entropy(p)
von_neumann_entropy(rho)
renyi_entropy(rho, alpha)
relative_entropy(rho, sigma)
fidelity(rho, sigma)
trace_distance(rho, sigma)
bures_distance(rho, sigma)
concurrence(rho)
entanglement_of_formation(rho)
bloch_vector(rho)
density_from_bloch(r)
pauli_expectation(paulis, rho)
qubit_channel_kraus(channel, p)
apply_kraus(kraus, rho)
depolarize(rho, p)
choi_from_kraus(kraus)
superoperator_from_kraus(kraus)
ptm_from_kraus(kraus, n_qubits)
kraus_from_choi(choi)
haar_state(normals)
haar_unitary(normals)
}
\arguments{
  \item{a}{a Hermitian matrix}
  \item{ket}{a state vector}
  \item{rho}{a density matrix}
  \item{sigma}{a density matrix}
  \item{b}{a matrix}
  \item{da}{dimension of the first subsystem}
  \item{db}{dimension of the second subsystem}
  \item{keep}{\code{"A"} or \code{"B"}}
  \item{which}{\code{"A"} or \code{"B"}}
  \item{p}{a probability or a vector of probabilities}
  \item{alpha}{the order of the entropy}
  \item{r}{Bloch vector (3 numbers)}
  \item{paulis}{character vector of I, X, Y, Z}
  \item{channel}{name of the channel}
  \item{kraus}{list of Kraus matrices}
  \item{n_qubits}{number of qubits}
  \item{choi}{a Choi matrix}
  \item{normals}{standard normal numbers}
}
\value{
  A number, a vector, a matrix or a list of matrices, as the page of each function says.
}
\examples{
rho <- density_from_ket(c(1, 0))
purity(rho)
von_neumann_entropy(diag(2) / 2)
}
