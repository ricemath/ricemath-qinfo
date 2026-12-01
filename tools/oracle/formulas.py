"""The oracle of ricemath-qinfo: routes O, S and X of every function.

Route O: the definition of each quantity in mpmath at 60 digits (mpmath eighe for the
Hermitian eigen decompositions). Route S: an independent mpmath calculation (the general
eigenvalue routine eig, singular values, matrix products in another order, the defining
property of a square root, the clock and shift operators, mpmath logm, mpmath qr). Route X:
numpy and scipy in float64 (a coarse check). No route calls the code under test.

Each function takes (variant, ints, args) as the fixture row holds them and returns a list of
values (complex values as re, im pairs in row-major order). A row that has no value raises
NoValueError.
"""

import math
import warnings
from collections.abc import Callable

import mpmath as mp
import numpy as np
import scipy.linalg

TINY = mp.mpf(10) ** -40
PAULI = {
    "I": ((1, 0), (0, 1)),
    "X": ((0, 1), (1, 0)),
    "Y": ((0, -1j), (1j, 0)),
    "Z": ((1, 0), (0, -1)),
}

Args = list[float]
Vals = list[mp.mpf]


class NoValueError(Exception):
    """The quantity has no finite value (Error::NoValue)."""


# ---- mpmath helpers --------------------------------------------------------------------------


def cpairs(args: Args, n: int) -> list[mp.mpc]:
    """Return n complex values from re;im pairs."""
    return [mp.mpc(args[2 * i], args[2 * i + 1]) for i in range(n)]


def mat(args: Args, d: int) -> mp.matrix:
    """Return the d x d complex matrix of the re;im pairs (row-major), as given."""
    z = cpairs(args, d * d)
    m = mp.matrix(d, d)
    for i in range(d):
        for j in range(d):
            m[i, j] = z[i * d + j]
    return m


def herm(args: Args, d: int) -> mp.matrix:
    """Return the Hermitian matrix of the lower triangle and the real diagonal."""
    m = mat(args, d)
    for i in range(d):
        m[i, i] = mp.mpc(m[i, i].real, 0)
        for j in range(i + 1, d):
            m[i, j] = mp.conj(m[j, i])
    return m


def eye(d: int) -> mp.matrix:
    """Return the identity matrix."""
    return mp.eye(d) * mp.mpc(1, 0)


def adj(m: mp.matrix) -> mp.matrix:
    """Return the conjugate transpose."""
    return m.transpose_conj()


def flat(m: mp.matrix) -> Vals:
    """Return re, im pairs of a matrix (row-major) or of a column vector."""
    out = []
    for i in range(m.rows):
        for j in range(m.cols):
            z = mp.mpc(m[i, j])
            out += [z.real, z.imag]
    return out


def kronm(a: mp.matrix, b: mp.matrix) -> mp.matrix:
    """Return the Kronecker product."""
    out = mp.matrix(a.rows * b.rows, a.cols * b.cols)
    for i in range(a.rows):
        for j in range(a.cols):
            for k in range(b.rows):
                for m in range(b.cols):
                    out[i * b.rows + k, j * b.cols + m] = a[i, j] * b[k, m]
    return out


def eigh(m: mp.matrix) -> tuple[Vals, mp.matrix]:
    """Return the eigenvalues (ascending) and the eigenvectors of a Hermitian matrix."""
    e, q = mp.eighe(m)
    order = sorted(range(m.rows), key=lambda i: e[i])
    vals = [mp.mpf(mp.re(e[i])) for i in order]
    v = mp.matrix(m.rows, m.rows)
    for c, i in enumerate(order):
        for r in range(m.rows):
            v[r, c] = q[r, i]
    return vals, v


def eig_general(m: mp.matrix) -> Vals:
    """Return the real parts of the eigenvalues of the general routine, ascending."""
    e = mp.eig(m, left=False, right=False)
    return sorted(mp.re(z) for z in e)


def clamp(vals: Vals) -> Vals:
    """Return the values with |v| <= 1e-40 max |v| set to 0 (exact zeros of the inputs)."""
    top = max((abs(v) for v in vals), default=mp.mpf(0))
    return [mp.mpf(0) if abs(v) <= TINY * max(top, 1) else v for v in vals]


def psd(vals: Vals) -> Vals:
    """Return the clamped eigenvalues of a PSD matrix (raise for a negative one)."""
    out = clamp(vals)
    if any(v < 0 for v in out):
        msg = "negative eigenvalue"
        raise ValueError(msg)
    return out


def ent(vals: Vals) -> mp.mpf:
    """Return -sum v log2 v over the values above 0."""
    return -mp.fsum(v * mp.log(v, 2) for v in vals if v > 0)


def sqrt_psd(m: mp.matrix) -> mp.matrix:
    """Return the PSD square root by the eigen decomposition."""
    vals, v = eigh(m)
    vals = psd(vals)
    d = m.rows
    out = mp.matrix(d, d)
    for k in range(d):
        s = mp.sqrt(vals[k])
        for i in range(d):
            for j in range(d):
                out[i, j] += s * v[i, k] * mp.conj(v[j, k])
    return out


def trace(m: mp.matrix) -> mp.mpc:
    """Return the trace."""
    return mp.fsum(m[i, i] for i in range(m.rows))


def pauli_word(word: str) -> mp.matrix:
    """Return the matrix of a Pauli string (first letter on the most significant qubit)."""
    m = eye(1)
    for ch in word:
        m = kronm(m, mp.matrix(PAULI[ch]))
    return m


def words(n: int) -> list[str]:
    """Return the Pauli strings of n qubits in lexicographic order of I, X, Y, Z."""
    out = [""]
    for _ in range(n):
        out = [w + c for w in out for c in "IXYZ"]
    return out


def kraus_list(args: Args, d: int) -> list[mp.matrix]:
    """Return the Kraus operators (n blocks of d x d)."""
    n = len(args) // (2 * d * d)
    return [mat(args[2 * d * d * k:], d) for k in range(n)]


def apply(ks: list[mp.matrix], x: mp.matrix) -> mp.matrix:
    """Return sum K x K^dagger."""
    out = mp.matrix(x.rows, x.cols)
    for k in ks:
        out += k * x * adj(k)
    return out


def unit(d: int, i: int, j: int) -> mp.matrix:
    """Return |i><j|."""
    m = mp.matrix(d, d)
    m[i, j] = 1
    return m


def vec(m: mp.matrix) -> mp.matrix:
    """Return the column-stacking vector of m."""
    d = m.rows
    v = mp.matrix(d * d, 1)
    for j in range(d):
        for i in range(d):
            v[j * d + i] = m[i, j]
    return v


def ptranspose_o(da: int, db: int, which: str, rho: mp.matrix) -> mp.matrix:
    """Return the partial transpose by the index rule."""
    n = da * db
    out = mp.matrix(n, n)
    for i in range(da):
        for k in range(db):
            for j in range(da):
                for m in range(db):
                    src = (j * db + k, i * db + m) if which == "A" else (i * db + m, j * db + k)
                    out[i * db + k, j * db + m] = rho[src]
    return out


def ptranspose_s(da: int, db: int, which: str, rho: mp.matrix) -> mp.matrix:
    """Return the partial transpose as sum (E_ij x I) rho (E_ij x I) (or on B)."""
    n = da * db
    out = mp.matrix(n, n)
    dd = da if which == "A" else db
    for i in range(dd):
        for j in range(dd):
            e = unit(dd, i, j)
            big = kronm(e, eye(db)) if which == "A" else kronm(eye(da), e)
            out += big * rho * big
    return out


def svals(m: mp.matrix) -> Vals:
    """Return the singular values."""
    s = mp.svd_c(m, compute_uv=False)
    return [mp.mpf(s[i]) for i in range(s.rows)]


# ---- the seed functions ----------------------------------------------------------------------


def o_eig(_v: str, ints: list[int], a: Args) -> Vals:
    """Eigenvalues by eighe."""
    return eigh(herm(a, ints[0]))[0]


def s_eig(_v: str, ints: list[int], a: Args) -> Vals:
    """Eigenvalues by the general routine eig."""
    return eig_general(herm(a, ints[0]))


def o_sqrt(_v: str, ints: list[int], a: Args) -> Vals:
    """PSD square root by eighe."""
    return flat(sqrt_psd(herm(a, ints[0])))


def s_sqrt(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the defining property: R^2 = A, R Hermitian with no negative eigenvalue."""
    m = herm(a, ints[0])
    r = sqrt_psd(m)
    top = max(1, mp.mnorm(m, 1))
    if mp.mnorm(r * r - m, 1) > mp.mpf(10) ** -50 * top or mp.mnorm(r - adj(r), 1) > TINY:
        msg = "square root property fails"
        raise ValueError(msg)
    if min(eig_general(r)) < -(mp.mpf(10) ** -25):
        msg = "square root is not PSD"
        raise ValueError(msg)
    return flat(r)


def o_ket(_v: str, ints: list[int], a: Args) -> Vals:
    """psi_i conj(psi_j) by the loops."""
    z = cpairs(a, ints[0])
    return [w for zi in z for zj in z for w in (mp.re(zi * mp.conj(zj)), mp.im(zi * mp.conj(zj)))]


def s_ket(_v: str, ints: list[int], a: Args) -> Vals:
    """Psi psi^H as a matrix product."""
    psi = mp.matrix(cpairs(a, ints[0]))
    return flat(psi * adj(psi))


def o_purity(_v: str, ints: list[int], a: Args) -> Vals:
    """Tr(rho rho)."""
    r = herm(a, ints[0])
    return [mp.re(trace(r * r))]


def s_purity(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum of |rho_ij|^2."""
    r = herm(a, ints[0])
    return [mp.fsum(abs(r[i, j]) ** 2 for i in range(r.rows) for j in range(r.cols))]


# ---- composite and partial transpose ---------------------------------------------------------


def o_kron(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the Kronecker product by the index rule."""
    da, db = ints
    return flat(kronm(mat(a, da), mat(a[2 * da * da:], db)))


def s_kron(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the (A x I)(I x B)."""
    da, db = ints
    return flat(kronm(mat(a, da), eye(db)) * kronm(eye(da), mat(a[2 * da * da:], db)))


def o_ptrace(v: str, ints: list[int], a: Args) -> Vals:
    """Partial trace by the index rule."""
    da, db = ints
    r = mat(a, da * db)
    if v == "A":
        out = mp.matrix(da, da)
        for i in range(da):
            for j in range(da):
                out[i, j] = mp.fsum(r[i * db + k, j * db + k] for k in range(db))
    else:
        out = mp.matrix(db, db)
        for i in range(db):
            for j in range(db):
                out[i, j] = mp.fsum(r[k * db + i, k * db + j] for k in range(da))
    return flat(out)


def s_ptrace(v: str, ints: list[int], a: Args) -> Vals:
    """Partial trace as a sum of (I x <j|) rho (I x |j>)."""
    da, db = ints
    r = mat(a, da * db)
    keep, other = (da, db) if v == "A" else (db, da)
    out = mp.matrix(keep, keep)
    for j in range(other):
        e = mp.matrix(other, 1)
        e[j] = 1
        big = kronm(eye(da), e) if v == "A" else kronm(e, eye(db))
        out += adj(big) * r * big
    return flat(out)


def o_ptranspose(v: str, ints: list[int], a: Args) -> Vals:
    """Partial transpose by the index rule."""
    da, db = ints
    return flat(ptranspose_o(da, db, v, mat(a, da * db)))


def s_ptranspose(v: str, ints: list[int], a: Args) -> Vals:
    """Partial transpose as a sum of products."""
    da, db = ints
    return flat(ptranspose_s(da, db, v, mat(a, da * db)))


def o_neg(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum of |negative eigenvalues| of the partial transpose."""
    da, db = ints
    vals = clamp(eigh(ptranspose_o(da, db, "B", herm(a, da * db)))[0])
    return [-mp.fsum(x for x in vals if x < 0)]


def s_neg(_v: str, ints: list[int], a: Args) -> Vals:
    """(trace norm - trace) / 2 with singular values."""
    da, db = ints
    r = herm(a, da * db)
    pt = ptranspose_s(da, db, "A", r)
    return [(mp.fsum(svals(pt)) - mp.re(trace(r))) / 2]


def o_logneg(_v: str, ints: list[int], a: Args) -> Vals:
    """log2 of the trace norm of the partial transpose (eigenvalues)."""
    da, db = ints
    vals = eigh(ptranspose_o(da, db, "B", herm(a, da * db)))[0]
    return [mp.log(mp.fsum(abs(x) for x in vals), 2)]


def s_logneg(_v: str, ints: list[int], a: Args) -> Vals:
    """log2 of the trace norm (singular values, transpose on A)."""
    da, db = ints
    return [mp.log(mp.fsum(svals(ptranspose_s(da, db, "A", herm(a, da * db)))), 2)]


# ---- entropies ---------------------------------------------------------------------------------


def o_shannon(_v: str, _i: list[int], a: Args) -> Vals:
    """-sum p log2 p."""
    return [ent([mp.mpf(x) for x in a])]


def s_shannon(_v: str, _i: list[int], a: Args) -> Vals:
    """-(sum p ln p) / ln 2, reverse order."""
    return [-mp.fsum(mp.mpf(x) * mp.log(x) for x in reversed(a) if x > 0) / mp.log(2)]


def o_vn(_v: str, ints: list[int], a: Args) -> Vals:
    """Von Neumann entropy by eighe."""
    return [ent(psd(eigh(herm(a, ints[0]))[0]))]


def s_vn(_v: str, ints: list[int], a: Args) -> Vals:
    """Von Neumann entropy by eig."""
    return [ent(clamp(eig_general(herm(a, ints[0]))))]


def renyi_of(alpha: mp.mpf, vals: Vals) -> mp.mpf:
    """Renyi entropy of order alpha of the values above 0."""
    if alpha == 1:
        return ent(vals)
    return mp.log(mp.fsum(v**alpha for v in vals if v > 0), 2) / (1 - alpha)


def o_renyi(_v: str, ints: list[int], a: Args) -> Vals:
    """Renyi entropy by eighe."""
    return [renyi_of(mp.mpf(a[0]), psd(eigh(herm(a[1:], ints[0]))[0]))]


def s_renyi(_v: str, ints: list[int], a: Args) -> Vals:
    """Renyi entropy by eig."""
    return [renyi_of(mp.mpf(a[0]), clamp(eig_general(herm(a[1:], ints[0]))))]


def o_relative(_v: str, ints: list[int], a: Args) -> Vals:
    """Relative entropy by the two eigen decompositions."""
    d = ints[0]
    lam, v = eigh(herm(a, d))
    mu, w = eigh(herm(a[2 * d * d:], d))
    lam, mu = psd(lam), psd(mu)
    ov = adj(v) * w
    out = -ent(lam)
    for j in range(d):
        mass = mp.fsum(lam[i] * abs(ov[i, j]) ** 2 for i in range(d))
        if mu[j] > 0:
            out -= mass * mp.log(mu[j], 2)
        elif mass > TINY:
            raise NoValueError
    return [out]


def s_relative(_v: str, ints: list[int], a: Args) -> Vals:
    """Tr(rho log rho) - Tr(rho logm sigma); diagonal formula for a singular sigma."""
    d = ints[0]
    r, s = herm(a, d), herm(a[2 * d * d:], d)
    first = -ent(clamp(eig_general(r)))
    if min(clamp(eig_general(s))) > 0:
        return [first - mp.re(trace(r * mp.logm(s))) / mp.log(2)]
    for i in range(d):
        for j in range(d):
            if i != j and (r[i, j] != 0 or s[i, j] != 0):
                msg = "singular sigma rows must be diagonal"
                raise ValueError(msg)
    out = mp.mpf(0)
    for i in range(d):
        p, q = mp.re(r[i, i]), mp.re(s[i, i])
        if p > 0:
            if q <= 0:
                raise NoValueError
            out += p * mp.log(p / q, 2)
    return [out]


# ---- distances -----------------------------------------------------------------------------


def sf_o(r: mp.matrix, s: mp.matrix) -> mp.mpf:
    """Sum sqrt(mu) of S sigma S by eighe."""
    sq = sqrt_psd(r)
    return mp.fsum(mp.sqrt(x) for x in psd(eigh(sq * s * sq)[0]))


def sf_s(r: mp.matrix, s: mp.matrix) -> mp.mpf:
    """Sum sqrt(eigenvalues of rho sigma) by eig."""
    vals = clamp(eig_general(r * s))
    return mp.fsum(mp.sqrt(x) for x in vals if x > 0)


def two(a: Args, d: int) -> tuple[mp.matrix, mp.matrix]:
    """Return rho and sigma."""
    return herm(a, d), herm(a[2 * d * d:], d)


def o_fid(_v: str, ints: list[int], a: Args) -> Vals:
    """Fidelity, route O."""
    return [sf_o(*two(a, ints[0])) ** 2]


def s_fid(_v: str, ints: list[int], a: Args) -> Vals:
    """Fidelity, route S."""
    return [sf_s(*two(a, ints[0])) ** 2]


def o_td(_v: str, ints: list[int], a: Args) -> Vals:
    """Trace distance by eighe."""
    r, s = two(a, ints[0])
    return [mp.fsum(abs(x) for x in eigh(r - s)[0]) / 2]


def s_td(_v: str, ints: list[int], a: Args) -> Vals:
    """Trace distance by singular values."""
    r, s = two(a, ints[0])
    return [mp.fsum(svals(r - s)) / 2]


def bures(r: mp.matrix, s: mp.matrix, sf: mp.mpf) -> mp.mpf:
    """sqrt(max(0, Tr rho + Tr sigma - 2 sF))."""
    b2 = mp.re(trace(r)) + mp.re(trace(s)) - 2 * sf
    return mp.mpf(0) if b2 <= TINY else mp.sqrt(b2)


def o_bures(_v: str, ints: list[int], a: Args) -> Vals:
    """Bures distance, route O."""
    r, s = two(a, ints[0])
    return [bures(r, s, sf_o(r, s))]


def s_bures(_v: str, ints: list[int], a: Args) -> Vals:
    """Bures distance, route S."""
    r, s = two(a, ints[0])
    return [bures(r, s, sf_s(r, s))]


# ---- concurrence -----------------------------------------------------------------------------


def tilde(r: mp.matrix) -> mp.matrix:
    """Return (Y x Y) conj(rho) (Y x Y)."""
    yy = kronm(mp.matrix(PAULI["Y"]), mp.matrix(PAULI["Y"]))
    rc = mp.matrix(4, 4)
    for i in range(4):
        for j in range(4):
            rc[i, j] = mp.conj(r[i, j])
    return yy * rc * yy


def conc_from(lam: Vals) -> mp.mpf:
    """max(0, l1 - l2 - l3 - l4) of the values sorted descending."""
    lam = sorted(lam, reverse=True)
    return max(mp.mpf(0), lam[0] - lam[1] - lam[2] - lam[3])


def o_conc(_v: str, _i: list[int], a: Args) -> Vals:
    """Concurrence by eighe of S rho~ S."""
    r = herm(a, 4)
    sq = sqrt_psd(r)
    return [conc_from([mp.sqrt(x) for x in psd(eigh(sq * tilde(r) * sq)[0])])]


def s_conc(_v: str, _i: list[int], a: Args) -> Vals:
    """Concurrence by eig of rho rho~."""
    r = herm(a, 4)
    vals = clamp(eig_general(r * tilde(r)))
    return [conc_from([mp.sqrt(max(x, 0)) for x in vals])]


def h_of_c(c: mp.mpf) -> mp.mpf:
    """h((1 + sqrt(1 - C^2)) / 2)."""
    x = (1 + mp.sqrt(1 - c * c)) / 2
    return ent([x, 1 - x])


def o_eof(v: str, i: list[int], a: Args) -> Vals:
    """Entanglement of formation, route O."""
    return [h_of_c(o_conc(v, i, a)[0])]


def s_eof(v: str, i: list[int], a: Args) -> Vals:
    """Entanglement of formation, route S."""
    return [h_of_c(s_conc(v, i, a)[0])]


# ---- Pauli and Bloch -------------------------------------------------------------------------


def o_bloch(_v: str, _i: list[int], a: Args) -> Vals:
    """(2 Re rho10, 2 Im rho10, rho00 - rho11)."""
    r = herm(a, 2)
    return [2 * mp.re(r[1, 0]), 2 * mp.im(r[1, 0]), mp.re(r[0, 0] - r[1, 1])]


def s_bloch(_v: str, _i: list[int], a: Args) -> Vals:
    """Tr(sigma_k rho)."""
    r = herm(a, 2)
    return [mp.re(trace(mp.matrix(PAULI[c]) * r)) for c in "XYZ"]


def o_from_bloch(_v: str, _i: list[int], a: Args) -> Vals:
    """(I + r . sigma) / 2 by matrices."""
    m = eye(2)
    for c, x in zip("XYZ", a, strict=True):
        m += mp.matrix(PAULI[c]) * mp.mpf(x)
    return flat(m / 2)


def s_from_bloch(_v: str, _i: list[int], a: Args) -> Vals:
    """Return the four entries written out."""
    x, y, z = (mp.mpf(v) for v in a)
    m = mp.matrix([[(1 + z) / 2, mp.mpc(x, -y) / 2], [mp.mpc(x, y) / 2, (1 - z) / 2]])
    return flat(m)


def o_pauli(v: str, _i: list[int], a: Args) -> Vals:
    """Tr(P rho) with the Kronecker product of the letters."""
    d = 2 ** len(v)
    return [mp.re(trace(pauli_word(v) * herm(a, d)))]


def s_pauli(v: str, _i: list[int], a: Args) -> Vals:
    """Sum over k of phi_k rho[k, pi(k)] (P is a monomial matrix)."""
    n = len(v)
    d = 2**n
    r = herm(a, d)
    out = mp.mpc(0)
    for k in range(d):
        phase, target = mp.mpc(1), 0
        for q, ch in enumerate(v):
            bit = (k >> (n - 1 - q)) & 1
            m = PAULI[ch]
            out_bit = 1 - bit if ch in "XY" else bit
            phase *= m[out_bit][bit]
            target |= out_bit << (n - 1 - q)
        out += phase * r[k, target]
    return [mp.re(out)]


# ---- channels ----------------------------------------------------------------------------------


def qubit_kraus(kind: str, p: mp.mpf) -> list[mp.matrix]:
    """Kraus operators of a qubit channel (the stub doc of channel)."""
    i, x, y, z = (mp.matrix(PAULI[c]) for c in "IXYZ")
    if kind in {"BitFlip", "PhaseFlip", "BitPhaseFlip"}:
        other = {"BitFlip": x, "PhaseFlip": z, "BitPhaseFlip": y}[kind]
        return [i * mp.sqrt(1 - p), other * mp.sqrt(p)]
    if kind == "Depolarizing":
        q = mp.sqrt(p / 4)
        return [i * mp.sqrt(1 - 3 * p / 4), x * q, y * q, z * q]
    a = mp.sqrt(1 - p)
    if kind == "AmplitudeDamping":
        return [mp.matrix([[1, 0], [0, a]]), mp.matrix([[0, mp.sqrt(p)], [0, 0]])]
    return [mp.matrix([[1, 0], [0, a]]), mp.matrix([[0, 0], [0, mp.sqrt(p)]])]


def o_qkraus(v: str, _i: list[int], a: Args) -> Vals:
    """Return the Kraus operators written out."""
    out = []
    for k in qubit_kraus(v, mp.mpf(a[0])):
        out += flat(k)
    return out


def s_qkraus(v: str, _i: list[int], a: Args) -> Vals:
    """Completeness and the action on |1><1| and |+><+| against the channel formulas."""
    p = mp.mpf(a[0])
    ks = qubit_kraus(v, p)
    tol = mp.mpf(10) ** -50
    if mp.mnorm(apply([adj(k) for k in ks], eye(2)) - eye(2), 1) > tol:
        msg = "Kraus set is not complete"
        raise ValueError(msg)
    one, plus = unit(2, 1, 1), mp.matrix([[0.5, 0.5], [0.5, 0.5]])
    i, x, y, z = (mp.matrix(PAULI[c]) for c in "IXYZ")
    for rho in (one, plus):
        want = {
            "BitFlip": (1 - p) * rho + p * x * rho * x,
            "PhaseFlip": (1 - p) * rho + p * z * rho * z,
            "BitPhaseFlip": (1 - p) * rho + p * y * rho * y,
            "Depolarizing": (1 - p) * rho + p * trace(rho) * i / 2,
            "AmplitudeDamping": mp.matrix([[rho[0, 0] + p * rho[1, 1],
                                            mp.sqrt(1 - p) * rho[0, 1]],
                                           [mp.sqrt(1 - p) * rho[1, 0], (1 - p) * rho[1, 1]]]),
            "PhaseDamping": mp.matrix([[rho[0, 0], mp.sqrt(1 - p) * rho[0, 1]],
                                       [mp.sqrt(1 - p) * rho[1, 0], rho[1, 1]]]),
        }[v]
        if mp.mnorm(apply(ks, rho) - want, 1) > tol:
            msg = f"channel {v} differs from its formula"
            raise ValueError(msg)
    return o_qkraus(v, _i, a)


def o_apply(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum K rho K^dagger."""
    d = ints[0]
    return flat(apply(kraus_list(a[: -2 * d * d], d), mat(a[-2 * d * d:], d)))


def superop(ks: list[mp.matrix]) -> mp.matrix:
    """Sum conj(K) x K."""
    d = ks[0].rows
    out = mp.matrix(d * d, d * d)
    for k in ks:
        kc = mp.matrix(d, d)
        for i in range(d):
            for j in range(d):
                kc[i, j] = mp.conj(k[i, j])
        out += kronm(kc, k)
    return out


def s_apply(_v: str, ints: list[int], a: Args) -> Vals:
    """vec(out) = S vec(rho), unstacked."""
    d = ints[0]
    v = superop(kraus_list(a[: -2 * d * d], d)) * vec(mat(a[-2 * d * d:], d))
    out = mp.matrix(d, d)
    for j in range(d):
        for i in range(d):
            out[i, j] = v[j * d + i]
    return flat(out)


def o_depol(_v: str, ints: list[int], a: Args) -> Vals:
    """(1 - p) rho + p Tr(rho) I / d."""
    d = ints[0]
    p, r = mp.mpf(a[0]), mat(a[1:], d)
    return flat((1 - p) * r + eye(d) * (p * trace(r) / d))


def s_depol(_v: str, ints: list[int], a: Args) -> Vals:
    """(1 - p) rho + p (1/d^2) sum over the clock and shift operators."""
    d = ints[0]
    p, r = mp.mpf(a[0]), mat(a[1:], d)
    shift, clock = mp.matrix(d, d), mp.matrix(d, d)
    for i in range(d):
        shift[(i + 1) % d, i] = 1
        clock[i, i] = mp.expjpi(mp.mpf(2 * i) / d)
    twirl = mp.matrix(d, d)
    for s in range(d):
        for c in range(d):
            u = (shift**s) * (clock**c)
            twirl += u * r * adj(u)
    return flat((1 - p) * r + twirl * (p / (d * d)))


def o_choi(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum v v^dagger with v[i d + k] = K[k, i]."""
    d = ints[0]
    out = mp.matrix(d * d, d * d)
    for k in kraus_list(a, d):
        v = mp.matrix(d * d, 1)
        for i in range(d):
            for m in range(d):
                v[i * d + m] = k[m, i]
        out += v * adj(v)
    return flat(out)


def s_choi(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum |i><j| x E(|i><j|)."""
    d = ints[0]
    ks = kraus_list(a, d)
    out = mp.matrix(d * d, d * d)
    for i in range(d):
        for j in range(d):
            out += kronm(unit(d, i, j), apply(ks, unit(d, i, j)))
    return flat(out)


def o_superop(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum conj(K) x K."""
    return flat(superop(kraus_list(a, ints[0])))


def s_superop(_v: str, ints: list[int], a: Args) -> Vals:
    """Column l d + k is vec(E(|k><l|))."""
    d = ints[0]
    ks = kraus_list(a, d)
    out = mp.matrix(d * d, d * d)
    for k in range(d):
        for m in range(d):
            col = vec(apply(ks, unit(d, k, m)))
            for r in range(d * d):
                out[r, m * d + k] = col[r]
    return flat(out)


def o_ptm(_v: str, ints: list[int], a: Args) -> Vals:
    """(1/d) Re Tr(P_a E(P_b))."""
    n = ints[0]
    d = 2**n
    ks = kraus_list(a, d)
    ws = words(n)
    return [mp.re(trace(pauli_word(x) * apply(ks, pauli_word(y)))) / d for x in ws for y in ws]


def s_ptm(_v: str, ints: list[int], a: Args) -> Vals:
    """(1/d) Re vec(P_a)^dagger S vec(P_b)."""
    n = ints[0]
    d = 2**n
    s = superop(kraus_list(a, d))
    ws = words(n)
    vs = {w: vec(pauli_word(w)) for w in ws}
    return [mp.re((adj(vs[x]) * s * vs[y])[0]) / d for x in ws for y in ws]


def o_kfc(_v: str, ints: list[int], a: Args) -> Vals:
    """Return [number of eigenvalues above 0 (eighe), the Choi matrix]."""
    d = ints[0]
    j = herm(a, d * d)
    vals = psd(eigh(j)[0])
    return [mp.mpf(sum(1 for x in vals if x > 0)), *flat(j)]


def s_kfc(_v: str, ints: list[int], a: Args) -> Vals:
    """Return [the rank by singular values, the Choi matrix]."""
    d = ints[0]
    j = herm(a, d * d)
    s = svals(j)
    return [mp.mpf(sum(1 for x in s if x > TINY * max(1, *s))), *flat(j)]


def o_haar_state(_v: str, ints: list[int], a: Args) -> Vals:
    """Z / ||z||."""
    z = cpairs(a, ints[0])
    s = mp.sqrt(mp.fsum(abs(x) ** 2 for x in z))
    if s == 0:
        raise NoValueError
    return [w for x in z for w in (mp.re(x / s), mp.im(x / s))]


def s_haar_state(_v: str, ints: list[int], a: Args) -> Vals:
    """Z / mp.norm(z)."""
    z = mp.matrix(cpairs(a, ints[0]))
    s = mp.norm(z)
    if s == 0:
        raise NoValueError
    return flat(z / s)


def o_haar_unitary(_v: str, ints: list[int], a: Args) -> Vals:
    """Q of mpmath qr with the phases that make the diagonal of R positive."""
    d = ints[0]
    q, r = mp.qr(mat(a, d))
    for j in range(d):
        if abs(r[j, j]) == 0:
            raise NoValueError
        ph = r[j, j] / abs(r[j, j])
        for i in range(d):
            q[i, j] *= ph
    return flat(q)


def s_haar_unitary(_v: str, ints: list[int], a: Args) -> Vals:
    """Classical Gram-Schmidt in mpmath."""
    d = ints[0]
    z = mat(a, d)
    q = mp.matrix(d, d)
    for j in range(d):
        v = z.column(j)
        for k in range(j):
            h = (adj(q.column(k)) * z.column(j))[0]
            v -= h * q.column(k)
        n = mp.norm(v)
        if n == 0:
            raise NoValueError
        for i in range(d):
            q[i, j] = v[i] / n
    return flat(q)


# ---- route X (numpy, scipy float64) -----------------------------------------------------------


def nmat(a: Args, d: int) -> np.ndarray:
    """Return the numpy complex matrix of re;im pairs."""
    x = np.array(a[: 2 * d * d], dtype=np.float64)
    return (x[0::2] + 1j * x[1::2]).reshape(d, d)


def nherm(a: Args, d: int) -> np.ndarray:
    """Return the Hermitian numpy matrix of the lower triangle."""
    m = nmat(a, d)
    low = np.tril(m, -1)
    return low + low.conj().T + np.diag(m.diagonal().real)


def nflat(z: np.ndarray) -> list[float]:
    """Return re, im pairs."""
    return [float(w) for v in np.asarray(z).reshape(-1) for w in (v.real, v.imag)]


def nent(vals: np.ndarray) -> float:
    """-sum v log2 v over v above 1e-12 max."""
    vals = np.asarray(vals)
    pos = vals[vals > 1e-12 * max(1.0, float(np.max(np.abs(vals))))]
    return float(-np.sum(pos * np.log2(pos)))


def npt(da: int, db: int, which: str, r: np.ndarray) -> np.ndarray:
    """Numpy partial transpose."""
    t = r.reshape(da, db, da, db)
    t = t.transpose(2, 1, 0, 3) if which == "A" else t.transpose(0, 3, 2, 1)
    return t.reshape(da * db, da * db)


def nsqrtm(m: np.ndarray) -> np.ndarray:
    """Scipy sqrtm (its warning for a singular matrix is not shown)."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return np.asarray(scipy.linalg.sqrtm(m), dtype=np.complex128)


def nkraus(a: Args, d: int) -> list[np.ndarray]:
    """Numpy Kraus operators."""
    n = len(a) // (2 * d * d)
    return [nmat(a[2 * d * d * k:], d) for k in range(n)]


def nwords(n: int) -> list[np.ndarray]:
    """Numpy Pauli strings in lexicographic order."""
    out = [np.eye(1)]
    for _ in range(n):
        out = [np.kron(w, np.array(PAULI[c])) for w in out for c in "IXYZ"]
    return out


def nfid(a: Args, d: int) -> float:
    """Scipy fidelity (Tr sqrt(sqrt rho sigma sqrt rho))^2."""
    r, s = nherm(a, d), nherm(a[2 * d * d:], d)
    sq = nsqrtm(r)
    return float(np.real(np.trace(nsqrtm(sq @ s @ sq))) ** 2)


def nconc(a: Args) -> float:
    """Numpy concurrence from eigvals of rho rho~."""
    r = nherm(a, 4)
    yy = np.kron(np.array(PAULI["Y"]), np.array(PAULI["Y"]))
    lam = np.sort(np.sqrt(np.abs(np.linalg.eigvals(r @ yy @ r.conj() @ yy).real)))[::-1]
    return float(max(0.0, lam[0] - lam[1] - lam[2] - lam[3]))


def nh(c: float) -> float:
    """Numpy binary entropy of (1 + sqrt(1 - c^2)) / 2."""
    x = (1 + math.sqrt(max(0.0, 1 - c * c))) / 2
    return nent(np.array([x, 1 - x]))


def x_eig(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh."""
    return [float(x) for x in np.linalg.eigvalsh(nherm(a, i[0]))]


def x_sqrt(_v: str, i: list[int], a: Args) -> list[float]:
    """Scipy sqrtm."""
    return nflat(nsqrtm(nherm(a, i[0])))


def x_ket(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy outer."""
    z = np.array(a[0::2]) + 1j * np.array(a[1::2])
    return nflat(np.outer(z, z.conj()))


def x_purity(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy Tr(rho rho)."""
    r = nherm(a, i[0])
    return [float(np.real(np.trace(r @ r)))]


def x_kron(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy kron."""
    return nflat(np.kron(nmat(a, i[0]), nmat(a[2 * i[0] * i[0]:], i[1])))


def x_ptrace(v: str, i: list[int], a: Args) -> list[float]:
    """Numpy einsum."""
    da, db = i
    t = nmat(a, da * db).reshape(da, db, da, db)
    return nflat(np.einsum("ijkj->ik", t) if v == "A" else np.einsum("ijil->jl", t))


def x_ptranspose(v: str, i: list[int], a: Args) -> list[float]:
    """Numpy transpose of the axes."""
    return nflat(npt(i[0], i[1], v, nmat(a, i[0] * i[1])))


def x_neg(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh of the partial transpose."""
    vals = np.linalg.eigvalsh(npt(i[0], i[1], "B", nherm(a, i[0] * i[1])))
    return [float(-np.sum(vals[vals < 0]))]


def x_logneg(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh of the partial transpose."""
    vals = np.linalg.eigvalsh(npt(i[0], i[1], "B", nherm(a, i[0] * i[1])))
    return [float(np.log2(np.sum(np.abs(vals))))]


def x_shannon(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy."""
    return [nent(np.array(a))]


def x_vn(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh."""
    return [nent(np.linalg.eigvalsh(nherm(a, i[0])))]


def x_renyi(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh."""
    vals = np.linalg.eigvalsh(nherm(a[1:], i[0]))
    if a[0] == 1:
        return [nent(vals)]
    vals = vals[vals > 1e-12]
    return [float(np.log2(np.sum(vals ** a[0])) / (1 - a[0]))]


def x_relative(_v: str, i: list[int], a: Args) -> list[float] | None:
    """Scipy logm (full-rank rows only)."""
    d = i[0]
    r, s = nherm(a, d), nherm(a[2 * d * d:], d)
    if np.min(np.linalg.eigvalsh(r)) < 1e-9 or np.min(np.linalg.eigvalsh(s)) < 1e-9:
        return None
    lr = np.asarray(scipy.linalg.logm(r))
    ls = np.asarray(scipy.linalg.logm(s))
    return [float(np.real(np.trace(r @ (lr - ls))) / math.log(2))]


def x_fid(_v: str, i: list[int], a: Args) -> list[float]:
    """Scipy sqrtm."""
    return [nfid(a, i[0])]


def x_td(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh."""
    d = i[0]
    vals = np.linalg.eigvalsh(nherm(a, d) - nherm(a[2 * d * d:], d))
    return [float(np.sum(np.abs(vals)) / 2)]


def x_bures(_v: str, i: list[int], a: Args) -> list[float]:
    """Scipy sqrtm."""
    d = i[0]
    tr = float(np.real(np.trace(nherm(a, d)) + np.trace(nherm(a[2 * d * d:], d))))
    return [math.sqrt(max(0.0, tr - 2 * math.sqrt(max(0.0, nfid(a, d)))))]


def x_conc(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy eigvals."""
    return [nconc(a)]


def x_eof(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy eigvals."""
    return [nh(nconc(a))]


def x_bloch(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy traces."""
    r = nherm(a, 2)
    return [float(np.real(np.trace(np.array(PAULI[c]) @ r))) for c in "XYZ"]


def x_from_bloch(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy sum of matrices."""
    m = np.eye(2) + sum(x * np.array(PAULI[c]) for c, x in zip("XYZ", a, strict=True))
    return nflat(m / 2)


def x_pauli(v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy kron and trace."""
    p = np.eye(1)
    for c in v:
        p = np.kron(p, np.array(PAULI[c]))
    return [float(np.real(np.trace(p @ nherm(a, 2 ** len(v)))))]


def x_apply(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy products."""
    d = i[0]
    r = nmat(a[-2 * d * d:], d)
    return nflat(sum(k @ r @ k.conj().T for k in nkraus(a[: -2 * d * d], d)))


def x_depol(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy."""
    d = i[0]
    r = nmat(a[1:], d)
    return nflat((1 - a[0]) * r + a[0] * np.trace(r) * np.eye(d) / d)


def x_choi(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy outer products."""
    ks = nkraus(a, i[0])
    return nflat(sum(np.outer(k.T.reshape(-1), k.T.reshape(-1).conj()) for k in ks))


def x_superop(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy kron."""
    return nflat(sum(np.kron(k.conj(), k) for k in nkraus(a, i[0])))


def x_ptm(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy traces."""
    dd = 2 ** i[0]
    ks = nkraus(a, dd)
    ws = nwords(i[0])
    return [float(np.real(np.trace(x @ sum(k @ y @ k.conj().T for k in ks)))) / dd
            for x in ws for y in ws]


def x_kfc(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh rank and the matrix."""
    j = nherm(a, i[0] * i[0])
    vals = np.linalg.eigvalsh(j)
    rank = int(np.sum(vals > 1e-9 * max(1.0, float(np.max(np.abs(vals))))))
    return [float(rank), *nflat(j)]


def x_haar_state(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy norm."""
    z = np.array(a[0::2]) + 1j * np.array(a[1::2])
    return nflat(z / np.linalg.norm(z))


def x_haar_unitary(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy qr with the phases of the diagonal of R."""
    q, r = np.linalg.qr(nmat(a, i[0]))
    ph = np.diagonal(r) / np.abs(np.diagonal(r))
    return nflat(q * ph)


XROUTES: dict[str, Callable[[str, list[int], Args], list[float] | None]] = {
    "hermitian_eigenvalues": x_eig,
    "hermitian_eigen": x_eig,
    "psd_sqrt": x_sqrt,
    "density_from_ket": x_ket,
    "purity": x_purity,
    "kron": x_kron,
    "partial_trace": x_ptrace,
    "partial_transpose": x_ptranspose,
    "negativity": x_neg,
    "log_negativity": x_logneg,
    "shannon_entropy": x_shannon,
    "von_neumann_entropy": x_vn,
    "renyi_entropy": x_renyi,
    "relative_entropy": x_relative,
    "fidelity": x_fid,
    "trace_distance": x_td,
    "bures_distance": x_bures,
    "concurrence": x_conc,
    "entanglement_of_formation": x_eof,
    "bloch_vector": x_bloch,
    "density_from_bloch": x_from_bloch,
    "pauli_expectation": x_pauli,
    "apply_kraus": x_apply,
    "depolarize": x_depol,
    "choi_from_kraus": x_choi,
    "superoperator_from_kraus": x_superop,
    "ptm_from_kraus": x_ptm,
    "kraus_from_choi": x_kfc,
    "haar_state": x_haar_state,
    "haar_unitary": x_haar_unitary,
}


ROUTES: dict[str, tuple[Callable[[str, list[int], Args], Vals],
                        Callable[[str, list[int], Args], Vals]]] = {
    "hermitian_eigenvalues": (o_eig, s_eig),
    "hermitian_eigen": (o_eig, s_eig),
    "psd_sqrt": (o_sqrt, s_sqrt),
    "density_from_ket": (o_ket, s_ket),
    "purity": (o_purity, s_purity),
    "kron": (o_kron, s_kron),
    "partial_trace": (o_ptrace, s_ptrace),
    "partial_transpose": (o_ptranspose, s_ptranspose),
    "negativity": (o_neg, s_neg),
    "log_negativity": (o_logneg, s_logneg),
    "shannon_entropy": (o_shannon, s_shannon),
    "von_neumann_entropy": (o_vn, s_vn),
    "renyi_entropy": (o_renyi, s_renyi),
    "relative_entropy": (o_relative, s_relative),
    "fidelity": (o_fid, s_fid),
    "trace_distance": (o_td, s_td),
    "bures_distance": (o_bures, s_bures),
    "concurrence": (o_conc, s_conc),
    "entanglement_of_formation": (o_eof, s_eof),
    "bloch_vector": (o_bloch, s_bloch),
    "density_from_bloch": (o_from_bloch, s_from_bloch),
    "pauli_expectation": (o_pauli, s_pauli),
    "qubit_channel_kraus": (o_qkraus, s_qkraus),
    "apply_kraus": (o_apply, s_apply),
    "depolarize": (o_depol, s_depol),
    "choi_from_kraus": (o_choi, s_choi),
    "superoperator_from_kraus": (o_superop, s_superop),
    "ptm_from_kraus": (o_ptm, s_ptm),
    "kraus_from_choi": (o_kfc, s_kfc),
    "haar_state": (o_haar_state, s_haar_state),
    "haar_unitary": (o_haar_unitary, s_haar_unitary),
}
