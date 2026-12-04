package qinfo

import "testing"

// Given generated bipartite matrices, when PPT and CCNR run, then O/X bounds and named errors hold.
func TestLogNegativityCcnrNormPartialTransposeRealignReplay(t *testing.T) {
	pptReplay[float64](t)
	pptReplay[float32](t)
}

func pptReplay[T Float](t *testing.T) {
	for group, names := range [][]string{{"partial_transpose", "negativity", "log_negativity"}, {"realign", "ccnr_norm"}} {
		path, want := replayPath[T](), 47
		if group == 1 {
			path, want = dataPath[T]("realignment"), 56
		}
		total := 0
		for _, name := range names {
			r := replay(t, path, name, func(v string, i []int, a []T) ([]T, error) {
				n, nw := i[0]*i[1], 2*MaxDim*MaxDim
				if group == 1 {
					nw = i[2]
				}
				if name == "partial_transpose" || name == "realign" {
					if group == 0 {
						nw = n * n
					}
					out := zeros[T](nw)
					var e error
					if group == 0 {
						e = PartialTranspose(i[0], i[1], subsystem(v), cm(a), out)
					} else {
						e = Realign(i[0], i[1], cm(a), out)
					}
					return flat(out[:min(n*n, len(out))]), e
				}
				var y T
				var e error
				switch name {
				case "negativity":
					y, e = Negativity(i[0], i[1], cm(a), zeros[T](nw))
				case "log_negativity":
					y, e = LogNegativity(i[0], i[1], cm(a), zeros[T](nw))
				default:
					y, e = CcnrNorm(i[0], i[1], cm(a), zeros[T](nw))
				}
				return []T{y}, e
			})
			total += r.rows
		}
		requireProperty(t, total == want, total, want)
	}
}

// Given Bell, product and arbitrary matrices, when PPT and CCNR run, then involution and entanglement identities hold.
func TestLogNegativityCcnrNormProperties(t *testing.T) {
	pptProperties[float64](t)
	pptProperties[float32](t)
}

func pptProperties[T Float](t *testing.T) {
	for _, dims := range [][2]int{{1, 1}, {2, 2}, {2, 3}, {3, 2}} {
		da, db := dims[0], dims[1]
		n := da * db
		rho, a, b, back := zeros[T](n*n), zeros[T](n*n), zeros[T](n*n), zeros[T](n*n)
		for i := range rho {
			rho[i] = NewComplex(T(i+1), T(i))
		}
		mustOK(t, PartialTranspose(da, db, SubsystemA, rho, a))
		mustOK(t, PartialTranspose(da, db, SubsystemB, rho, b))
		for _, which := range []Subsystem{SubsystemA, SubsystemB} {
			mustOK(t, PartialTranspose(da, db, which, rho, back))
			mustOK(t, PartialTranspose(da, db, which, back, a))
			requireProperty(t, maxDiff(widen(flat(a)), widen(flat(rho))) == 0, "involution")
		}
		mustOK(t, PartialTranspose(da, db, SubsystemA, rho, a))
		for i := range n {
			for j := range n {
				requireProperty(t, closeTo(a[i*n+j].Re, b[j*n+i].Re, 0) && closeTo(a[i*n+j].Im, b[j*n+i].Im, 0), "transpose relation")
			}
		}
	}
	pptValues[T](t)
}

func pptValues[T Float](t *testing.T) {
	for _, p := range []T{0, .5, 1} {
		rho, w := zeros[T](16), zeros[T](49)
		w[48] = NewComplex(T(17), T(-19))
		for i := range 4 {
			rho[i*4+i].Re = (1 - p) / 4
		}
		for _, i := range []int{0, 3, 12, 15} {
			rho[i].Re += T(p * .5)
		}
		n, e := Negativity(2, 2, rho, w)
		mustOK(t, e)
		l, e := LogNegativity(2, 2, rho, w)
		mustOK(t, e)
		c, e := CcnrNorm(2, 2, rho, w)
		mustOK(t, e)
		requireProperty(t, closeTo(w[48].Im, T(-19), 0), "CCNR tail")
		requireProperty(t, closeTo(n, fmax(T((T(3*p)-1)/4), 0), 64) && closeTo(l, log2(1+T(2*n)), 64) && closeTo(c, T(.5+T(1.5*p)), 32), "Werner")
		out := zeros[T](17)
		out[16] = NewComplex(T(17), T(-19))
		rho[0].Im = epsilon[T]()
		rho[3].Re += epsilon[T]()
		mustOK(t, Realign(2, 2, rho, out))
		requireProperty(t, closeTo(out[0].Im, T(0), 0) && closeTo(out[5].Re, rho[12].Re, 0), "Hermitian view")
		norm := T(0)
		for _, z := range out[:16] {
			norm += z.NormSqr()
		}
		pur := T(0)
		for _, z := range rho {
			pur += z.NormSqr()
		}
		requireProperty(t, closeTo(norm, pur, 32) && closeTo(out[16].Re, T(17), 0), "norm/tail")
	}
	pptBoundaries[T](t)
}

func pptBoundaries[T Float](t *testing.T) {
	for _, scale := range []T{1, 2} {
		rho := zeros[T](16)
		rho[0].Re = scale
		n, e := Negativity(2, 2, rho, zeros[T](32))
		mustOK(t, e)
		l, e := LogNegativity(2, 2, rho, zeros[T](32))
		mustOK(t, e)
		c, e := CcnrNorm(2, 2, rho, zeros[T](48))
		mustOK(t, e)
		requireProperty(t, closeTo(n, T(0), 0) && closeTo(l, log2(scale), 64) && closeTo(c, scale, 32), "product/scaling")
	}
	_, e := LogNegativity(2, 2, zeros[T](16), zeros[T](32))
	requireProperty(t, matchesError("NoValue", e), "zero trace")
	for _, dims := range [][2]int{{1, 1}, {1, 64}, {8, 8}} {
		da, db := dims[0], dims[1]
		rho := zeros[T](da * da * db * db)
		out := zeros[T](len(rho) + 2*da*da*da*da)
		c, e := CcnrNorm(da, db, rho, out)
		mustOK(t, e)
		requireProperty(t, closeTo(c, T(0), 0), "dimension boundary")
		mustOK(t, Realign(da, db, rho, out))
	}
}
