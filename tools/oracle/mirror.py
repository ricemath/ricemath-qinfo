"""A float32 and float64 mirror (numpy) of the stated methods of ricemath-qinfo.

The mirror follows the method of each function as the crate (or the stub module doc) states
it, in the same type: the Jacobi iteration of the eigen module, the eigenvalue cutoff, the
sums and products. Its error against the oracle sets the tolerance factor k of each fixture
row. It is not code under test, and it is not a validation route.
"""

import math

import numpy as np

MAX_SWEEPS = 64
PAULI_MATS = {
    "I": ((1, 0), (0, 1)),
    "X": ((0, 1), (1, 0)),
    "Y": ((0, -1j), (1j, 0)),
    "Z": ((1, 0), (0, -1)),
}


class NoValueError(Exception):
    """The method gives Error::NoValue."""


class InvalidInputError(Exception):
    """The method gives Error::InvalidInput (the name is the message)."""


class Ty:
    """The float type of a mirror run: real and complex numpy types and the epsilon."""

    def __init__(self, name: str) -> None:
        """Set the types of f32 or f64."""
        self.rt = np.float32 if name == "f32" else np.float64
        self.ct = np.complex64 if name == "f32" else np.complex128
        self.eps = self.rt(np.finfo(self.rt).eps)

    def real(self, v: float) -> np.floating:
        """Return v in the real type."""
        return self.rt(v)


def cmat(t: Ty, args: list[float], d: int) -> np.ndarray:
    """Return a d x d complex matrix from re;im pairs in row-major order."""
    a = np.array(args[: 2 * d * d], dtype=t.rt)
    return (a[0::2] + 1j * a[1::2]).astype(t.ct).reshape(d, d)


def cvec(t: Ty, args: list[float], n: int) -> np.ndarray:
    """Return a complex vector of n entries from re;im pairs."""
    a = np.array(args[: 2 * n], dtype=t.rt)
    return (a[0::2] + 1j * a[1::2]).astype(t.ct)


def flat(z: np.ndarray) -> list[float]:
    """Return re;im pairs of a complex array in row-major order."""
    out = []
    for v in np.asarray(z).reshape(-1):
        out += [float(v.real), float(v.imag)]
    return out


def lower(t: Ty, a: np.ndarray) -> np.ndarray:
    """Return the Hermitian matrix of the lower triangle and the real diagonal of a."""
    w = np.tril(a, -1)
    w = w + w.conj().T + np.diag(a.diagonal().real.astype(t.rt)).astype(t.ct)
    return w.astype(t.ct)


def rotate(t: Ty, w: np.ndarray, v: np.ndarray | None, p: int, q: int) -> None:
    """Apply one Jacobi rotation in the plane (p, q) to w (and to the columns of v)."""
    one = t.real(1)
    apq = w[p, q]
    g = t.real(np.hypot(t.real(apq.real), t.real(apq.imag)))
    if g == 0:
        return
    tau = (t.real(w[q, q].real) - t.real(w[p, p].real)) / (g + g)
    with np.errstate(over="ignore"):
        tt = one / (abs(tau) + np.sqrt(one + tau * tau))
    if tau < 0:
        tt = -tt
    c = one / np.sqrt(one + tt * tt)
    s = tt * c
    phc = t.ct(complex(apq.real / g, -(apq.imag / g)))
    tg = tt * g
    wpp, wqq = t.real(w[p, p].real) - tg, t.real(w[q, q].real) + tg
    x = w[:, p].copy()
    y = phc * w[:, q]
    xn = x * c - y * s
    yn = x * s + y * c
    keep = np.ones(w.shape[0], dtype=bool)
    keep[[p, q]] = False
    w[keep, p] = xn[keep]
    w[keep, q] = yn[keep]
    w[p, keep] = xn[keep].conj()
    w[q, keep] = yn[keep].conj()
    w[p, p], w[q, q], w[p, q], w[q, p] = wpp, wqq, 0, 0
    if v is not None:
        x = v[:, p].copy()
        y = phc * v[:, q]
        v[:, p] = x * c - y * s
        v[:, q] = x * s + y * c
    return


def jacobi(t: Ty, a: np.ndarray, *, vectors: bool) -> tuple[np.ndarray, np.ndarray | None]:
    """Return the eigenvalues (ascending) and the eigenvectors of the lower triangle of a."""
    d = a.shape[0]
    m = max(max(abs(t.real(z.real)), abs(t.real(z.imag))) for z in np.tril(a).reshape(-1))
    v = np.eye(d, dtype=t.ct) if vectors else None
    if m == 0:
        return np.zeros(d, dtype=t.rt), v
    e = math.frexp(float(m))[1]
    tl = np.tril(a)
    re = np.ldexp(tl.real.astype(t.rt), -e).astype(t.rt)
    im = np.ldexp(tl.imag.astype(t.rt), -e).astype(t.rt)
    w = lower(t, (re + 1j * im).astype(t.ct))
    fro2 = t.real(np.sum(w.real.astype(t.rt) ** 2 + w.imag.astype(t.rt) ** 2))
    tol = t.eps * t.eps * fro2
    for sweep in range(MAX_SWEEPS + 1):
        off = w - np.diag(w.diagonal())
        off2 = t.real(np.sum(off.real.astype(t.rt) ** 2 + off.imag.astype(t.rt) ** 2))
        if off2 <= tol:
            break
        if sweep == MAX_SWEEPS:
            raise NoValueError
        for p in range(d - 1):
            for q in range(p + 1, d):
                rotate(t, w, v, p, q)
    vals = np.ldexp(w.diagonal().real.astype(t.rt), e)
    order = np.argsort(vals, kind="stable")
    return vals[order], (v[:, order] if v is not None else None)


def cutoff(t: Ty, d: int, vals: np.ndarray) -> np.floating:
    """Return 8 d eps max |lambda|: eigenvalues at most this in modulus count as 0."""
    return t.real(8 * d) * t.eps * t.real(np.max(np.abs(vals)))


def psd_parts(t: Ty, a: np.ndarray, name: str) -> tuple[np.ndarray, np.ndarray]:
    """Return the eigenvalues (0 below the cutoff) and vectors of a PSD matrix."""
    vals, v = jacobi(t, a, vectors=True)
    c = cutoff(t, a.shape[0], vals)
    if np.any(vals < -c):
        raise InvalidInputError(name)
    return np.where(vals > c, vals, t.real(0)).astype(t.rt), v


def psd_sqrt(t: Ty, a: np.ndarray, name: str = "a") -> np.ndarray:
    """Return the PSD square root by the eigen decomposition with the cutoff."""
    vals, v = psd_parts(t, a, name)
    mu = np.sqrt(vals).astype(t.rt)
    return ((v * mu) @ v.conj().T).astype(t.ct)


def mul(t: Ty, a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Return the matrix product in the type."""
    return (a.astype(t.ct) @ b.astype(t.ct)).astype(t.ct)


def log2(t: Ty, x: np.ndarray) -> np.ndarray:
    """Return log2 in the type."""
    return np.log2(x.astype(t.rt)).astype(t.rt)


def entropy_of(t: Ty, vals: np.ndarray) -> np.floating:
    """Return -sum lambda log2 lambda over the eigenvalues above 0."""
    pos = vals[vals > 0]
    return t.real(-np.sum(pos * log2(t, pos)))


def kron(t: Ty, a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Return the Kronecker product."""
    return np.kron(a, b).astype(t.ct)


def ptrace(t: Ty, da: int, db: int, keep: str, rho: np.ndarray) -> np.ndarray:
    """Return the partial trace that keeps subsystem A or B."""
    r = rho.reshape(da, db, da, db)
    out = np.einsum("ijkj->ik", r) if keep == "A" else np.einsum("ijil->jl", r)
    return out.astype(t.ct)


def ptranspose(da: int, db: int, which: str, rho: np.ndarray) -> np.ndarray:
    """Return the partial transpose on subsystem A or B."""
    r = rho.reshape(da, db, da, db)
    r = r.transpose(2, 1, 0, 3) if which == "A" else r.transpose(0, 3, 2, 1)
    return r.reshape(da * db, da * db)


def neg_parts(t: Ty, da: int, db: int, rho: np.ndarray) -> np.ndarray:
    """Return the eigenvalues of the partial transpose (on B) of rho."""
    vals, _ = jacobi(t, lower(t, ptranspose(da, db, "B", lower(t, rho))), vectors=False)
    return vals


def fid_parts(t: Ty, rho: np.ndarray, sigma: np.ndarray) -> np.floating:
    """Return sum sqrt(mu) over the eigenvalues mu of S sigma S, S = sqrt(rho)."""
    s = psd_sqrt(t, rho, "rho")
    m = mul(t, mul(t, s, lower(t, sigma)), s)
    vals, _ = jacobi(t, m, vectors=False)
    c = cutoff(t, rho.shape[0], vals)
    if np.any(vals < -c):
        name = "sigma"
        raise InvalidInputError(name)
    return t.real(np.sum(np.sqrt(vals[vals > c])))


def conc_parts(t: Ty, rho: np.ndarray) -> np.floating:
    """Return the concurrence of a two-qubit matrix."""
    s = psd_sqrt(t, rho, "rho")
    h = lower(t, rho)
    sg = np.array([-1, 1, 1, -1], dtype=t.rt)
    tilde = (np.outer(sg, sg) * h[::-1, ::-1].conj()).astype(t.ct)
    m = mul(t, mul(t, s, tilde), s)
    vals, _ = jacobi(t, m, vectors=False)
    c = cutoff(t, 4, vals)
    lam = np.sort(np.sqrt(np.where(vals > c, vals, t.real(0)).astype(t.rt)))[::-1]
    return max(t.real(0), t.real(lam[0] - lam[1] - lam[2] - lam[3]))


def binary_entropy_of_concurrence(t: Ty, conc: np.floating) -> np.floating:
    """Return h((1 + sqrt(1 - C^2)) / 2) by the stable form of the stub doc."""
    one, half = t.real(1), t.real(0.5)
    if conc <= 0:
        return t.real(0)
    r = np.sqrt((one - conc) * (one + conc))
    x = (one + r) * half
    y = conc * conc / ((one + r) * t.real(2))
    out = t.real(0)
    for z in (x, y):
        if z > 0:
            out = out - z * np.log2(z)
    return t.real(out)


def pauli_matrix(t: Ty, word: str) -> np.ndarray:
    """Return the Pauli string matrix (first letter on the most significant qubit)."""
    m = np.array([[1]], dtype=t.ct)
    for ch in word:
        m = np.kron(m, np.array(PAULI_MATS[ch], dtype=t.ct))
    return m


def kraus_ops(t: Ty, args: list[float], d: int) -> list[np.ndarray]:
    """Return the Kraus operators of the args (n blocks of d x d)."""
    n = len(args) // (2 * d * d)
    return [cmat(t, args[2 * d * d * k:], d) for k in range(n)]


def channel(t: Ty, kraus: list[np.ndarray], x: np.ndarray) -> np.ndarray:
    """Return sum K x K^dagger."""
    out = np.zeros_like(x, dtype=t.ct)
    for k in kraus:
        out = out + mul(t, mul(t, k, x), k.conj().T)
    return out.astype(t.ct)


def qubit_kraus(t: Ty, kind: str, p: np.floating) -> list[np.ndarray]:
    """Return the Kraus operators of a qubit channel (the stub doc of channel)."""
    one, zero = t.real(1), t.real(0)
    sq = np.sqrt

    def mat(rows: tuple) -> np.ndarray:
        return np.array(rows, dtype=t.ct)

    eye, x = mat(PAULI_MATS["I"]), mat(PAULI_MATS["X"])
    y, z = mat(PAULI_MATS["Y"]), mat(PAULI_MATS["Z"])
    if kind in {"BitFlip", "PhaseFlip", "BitPhaseFlip"}:
        other = {"BitFlip": x, "PhaseFlip": z, "BitPhaseFlip": y}[kind]
        return [eye * sq(one - p), other * sq(p)]
    if kind == "Depolarizing":
        q = sq(p * t.real(0.25))
        return [eye * sq(one - p * t.real(0.75)), x * q, y * q, z * q]
    a = sq(one - p)
    if kind == "AmplitudeDamping":
        return [mat(((one, zero), (zero, a))), mat(((zero, sq(p)), (zero, zero)))]
    return [mat(((one, zero), (zero, a))), mat(((zero, zero), (zero, sq(p))))]


def gram_schmidt(t: Ty, z: np.ndarray) -> np.ndarray:
    """Return Q of the modified Gram-Schmidt method with one more pass (stub doc of haar)."""
    d = z.shape[0]
    q = np.zeros_like(z, dtype=t.ct)
    for j in range(d):
        v = z[:, j].astype(t.ct).copy()
        for _ in range(2):
            for k in range(j):
                h = t.ct(np.sum(q[:, k].conj() * v))
                v = (v - h * q[:, k]).astype(t.ct)
        r = t.real(np.sqrt(np.sum(v.real.astype(t.rt) ** 2 + v.imag.astype(t.rt) ** 2)))
        if r == 0:
            raise NoValueError
        q[:, j] = v / r
    return q


def _eig(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    vals, _ = jacobi(t, cmat(t, a, ints[0]), vectors=False)
    return [float(x) for x in vals]


def _sqrt(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    return flat(psd_sqrt(t, cmat(t, a, ints[0])))


def _ket(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    k = cvec(t, a, ints[0])
    return flat(np.outer(k, k.conj()).astype(t.ct))


def _purity(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    r = lower(t, cmat(t, a, ints[0]))
    return [float(np.sum(r.real.astype(t.rt) ** 2 + r.imag.astype(t.rt) ** 2))]


def _kron(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    da, db = ints
    return flat(kron(t, cmat(t, a, da), cmat(t, a[2 * da * da:], db)))


def _ptrace(t: Ty, ints: list[int], a: list[float], v: str) -> list[float]:
    da, db = ints
    return flat(ptrace(t, da, db, v, cmat(t, a, da * db)))


def _ptranspose(t: Ty, ints: list[int], a: list[float], v: str) -> list[float]:
    da, db = ints
    return flat(ptranspose(da, db, v, cmat(t, a, da * db)))


def _negativity(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    da, db = ints
    vals = neg_parts(t, da, db, cmat(t, a, da * db))
    return [float(-np.sum(vals[vals < 0]))]


def _log_negativity(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    da, db = ints
    vals = neg_parts(t, da, db, cmat(t, a, da * db))
    return [float(np.log2(t.real(np.sum(np.abs(vals)))))]


def _shannon(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [float(entropy_of(t, np.array(a, dtype=t.rt)))]


def _von_neumann(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    vals, _ = psd_parts(t, cmat(t, a, ints[0]), "rho")
    return [float(entropy_of(t, vals))]


def _renyi(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    alpha = t.real(a[0])
    vals, _ = psd_parts(t, cmat(t, a[1:], ints[0]), "rho")
    if alpha == 1:
        return [float(entropy_of(t, vals))]
    pos = vals[vals > 0]
    s = t.real(np.sum(np.power(pos, alpha).astype(t.rt)))
    return [float(t.real(np.log2(s)) / (t.real(1) - alpha))]


def _relative(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    lam, vr = psd_parts(t, cmat(t, a, d), "rho")
    mu, ws = psd_parts(t, cmat(t, a[2 * d * d:], d), "sigma")
    out = entropy_of(t, lam)
    out = -out
    ov = np.abs(vr.conj().T @ ws).astype(t.rt) ** 2
    mass = (lam[:, None] * ov).sum(axis=0).astype(t.rt)
    lim = t.real(8 * d) * t.eps * t.real(np.max(lam))
    for j in range(d):
        if mu[j] > 0:
            out = out - mass[j] * t.real(np.log2(mu[j]))
        elif mass[j] > lim:
            raise NoValueError
    return [float(out)]


def _fidelity(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    sf = fid_parts(t, cmat(t, a, d), cmat(t, a[2 * d * d:], d))
    return [float(sf * sf)]


def _trace_distance(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    diff = lower(t, cmat(t, a, d)) - lower(t, cmat(t, a[2 * d * d:], d))
    vals, _ = jacobi(t, diff.astype(t.ct), vectors=False)
    return [float(t.real(0.5) * t.real(np.sum(np.abs(vals))))]


def _bures(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    r, s = cmat(t, a, d), cmat(t, a[2 * d * d:], d)
    sf = fid_parts(t, r, s)
    tr = t.real(np.sum(r.diagonal().real)) + t.real(np.sum(s.diagonal().real))
    b2 = tr - (sf + sf)
    return [float(np.sqrt(max(b2, t.real(0))))]


def _concurrence(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [float(conc_parts(t, cmat(t, a, 4)))]


def _eof(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [float(binary_entropy_of_concurrence(t, conc_parts(t, cmat(t, a, 4))))]


def _bloch(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    r = cmat(t, a, 2)
    two = t.real(2)
    return [float(two * t.real(r[1, 0].real)), float(two * t.real(r[1, 0].imag)),
            float(t.real(r[0, 0].real) - t.real(r[1, 1].real))]


def _from_bloch(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    x, y, z = (t.real(v) for v in a)
    one, half = t.real(1), t.real(0.5)
    m = np.array([[complex((one + z) * half, 0), complex(x * half, -(y * half))],
                  [complex(x * half, y * half), complex((one - z) * half, 0)]], dtype=t.ct)
    return flat(m)


def _pauli(t: Ty, _i: list[int], a: list[float], v: str) -> list[float]:
    d = 2 ** len(v)
    r = lower(t, cmat(t, a, d))
    return [float(t.real(np.trace(mul(t, pauli_matrix(t, v), r)).real))]


def _qubit_kraus(t: Ty, _i: list[int], a: list[float], v: str) -> list[float]:
    out = []
    for k in qubit_kraus(t, v, t.real(a[0])):
        out += flat(k)
    return out


def _apply_kraus(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    rho = cmat(t, a[-2 * d * d:], d)
    return flat(channel(t, kraus_ops(t, a[: -2 * d * d], d), rho))


def _depolarize(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    p = t.real(a[0])
    rho = cmat(t, a[1:], d)
    tr = t.ct(np.sum(rho.diagonal()))
    out = rho * (t.real(1) - p) + np.eye(d, dtype=t.ct) * (tr * (p / t.real(d)))
    return flat(out.astype(t.ct))


def _choi(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    j = np.zeros((d * d, d * d), dtype=t.ct)
    for k in kraus_ops(t, a, d):
        vec = k.T.reshape(-1)
        j = j + np.outer(vec, vec.conj()).astype(t.ct)
    return flat(j)


def _superop(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    s = np.zeros((d * d, d * d), dtype=t.ct)
    for k in kraus_ops(t, a, d):
        s = s + np.kron(k.conj(), k).astype(t.ct)
    return flat(s)


def _ptm(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    n = ints[0]
    d = 2**n
    ks = kraus_ops(t, a, d)
    words = [""]
    for _ in range(n):
        words = [w + c for w in words for c in "IXYZ"]
    out = []
    for wa in words:
        pa = pauli_matrix(t, wa)
        for wb in words:
            e = channel(t, ks, pauli_matrix(t, wb))
            out.append(float(t.real(np.trace(mul(t, pa, e)).real) / t.real(d)))
    return out


def _kraus_from_choi(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    jm = cmat(t, a, d * d)
    vals, v = psd_parts(t, jm, "choi")
    rebuilt = np.zeros((d * d, d * d), dtype=t.ct)
    count = 0
    for k in range(d * d - 1, -1, -1):
        if vals[k] > 0:
            count += 1
            col = (v[:, k] * np.sqrt(vals[k])).astype(t.ct)
            rebuilt = rebuilt + np.outer(col, col.conj()).astype(t.ct)
    return [float(count), *flat(rebuilt)]


def _haar_state(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    z = cvec(t, a, ints[0])
    s = t.real(np.sum(z.real.astype(t.rt) ** 2 + z.imag.astype(t.rt) ** 2))
    if s == 0:
        raise NoValueError
    return flat((z / np.sqrt(s)).astype(t.ct))


def _haar_unitary(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    return flat(gram_schmidt(t, cmat(t, a, d)))


MIRRORS = {
    "hermitian_eigenvalues": _eig,
    "hermitian_eigen": _eig,
    "psd_sqrt": _sqrt,
    "density_from_ket": _ket,
    "purity": _purity,
    "kron": _kron,
    "partial_trace": _ptrace,
    "partial_transpose": _ptranspose,
    "negativity": _negativity,
    "log_negativity": _log_negativity,
    "shannon_entropy": _shannon,
    "von_neumann_entropy": _von_neumann,
    "renyi_entropy": _renyi,
    "relative_entropy": _relative,
    "fidelity": _fidelity,
    "trace_distance": _trace_distance,
    "bures_distance": _bures,
    "concurrence": _concurrence,
    "entanglement_of_formation": _eof,
    "bloch_vector": _bloch,
    "density_from_bloch": _from_bloch,
    "pauli_expectation": _pauli,
    "qubit_channel_kraus": _qubit_kraus,
    "apply_kraus": _apply_kraus,
    "depolarize": _depolarize,
    "choi_from_kraus": _choi,
    "superoperator_from_kraus": _superop,
    "ptm_from_kraus": _ptm,
    "kraus_from_choi": _kraus_from_choi,
    "haar_state": _haar_state,
    "haar_unitary": _haar_unitary,
}


def run(name: str, variant: str, ints: list[int], args: list[float], ty: str) -> list[float]:
    """Return the mirror result of one fixture row in the type ty ("f32" or "f64")."""
    t = Ty(ty)
    with np.errstate(divide="ignore", invalid="ignore"):
        return MIRRORS[name](t, ints, args, variant)
