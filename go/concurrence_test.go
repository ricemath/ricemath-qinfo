package qinfo

import "testing"

// Given reference states, when concurrence runs, then both precision routes and error names agree.
func TestConcurrencePureIConcurrenceEntanglementOfFormationReplay(t *testing.T) {
	concurrenceReplay[float64](t)
	concurrenceReplay[float32](t)
}

func concurrenceReplay[T Float](t *testing.T) {
	total := 0
	for group, path := range []string{replayPath[T](), dataPath[T]("pure_concurrence")} {
		for _, name := range [][]string{{"concurrence", "entanglement_of_formation"}, {"concurrence_pure", "i_concurrence"}}[group] {
			r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
				var y T
				var e error
				switch name {
				case "concurrence":
					y, e = Concurrence(cm(a), zeros[T](64))
				case "entanglement_of_formation":
					y, e = EntanglementOfFormation(cm(a), zeros[T](64))
				case "concurrence_pure":
					y, e = ConcurrencePure(cm(a))
				case "i_concurrence":
					y, e = IConcurrence(i[0], i[1], cm(a))
				}
				return []T{y}, e
			})
			total += r.rows
		}
	}
	requireProperty(t, total == 65, total)
}

// Given Bell, product and Werner states, when concurrence is evaluated, then identities, monotonicity and argument order hold.
func TestConcurrenceProperties(t *testing.T) {
	concurrenceProperties[float64](t)
	concurrenceProperties[float32](t)
	pureConcurrenceProperties[float64](t)
	pureConcurrenceProperties[float32](t)
}

func concurrenceProperties[T Float](t *testing.T) {
	previous := T(0)
	for _, p := range []T{0, .25, T(1) / 3, .5, .75, 1} {
		rho := zeros[T](16)
		for i := range 4 {
			rho[i*4+i] = ComplexReal((1 - p) / 4)
		}
		rho[5].Re += T(p * .5)
		rho[10].Re += T(p * .5)
		rho[6] = ComplexReal(T(-p * .5))
		rho[9] = rho[6]
		c, e := Concurrence(rho, zeros[T](64))
		mustOK(t, e)
		want := fmax(T((T(3*p)-1)*.5), 0)
		requireProperty(t, closeTo(c, want, 64), c, want)
		formation, e := EntanglementOfFormation(rho, zeros[T](64))
		mustOK(t, e)
		requireProperty(t, formation >= previous, "monotonicity")
		previous = formation
	}
}

func pureConcurrenceProperties[T Float](t *testing.T) {
	psi := []Complex[T]{{1, 0}, {0, 0}, {0, 0}, {1, 0}}
	c, e := ConcurrencePure(psi)
	mustOK(t, e)
	ic, e := IConcurrence(2, 2, psi)
	mustOK(t, e)
	requireProperty(t, !(!closeTo(c, T(1), 64) || !closeTo(c, ic, 64)), "Bell")
	for i := range psi {
		psi[i] = psi[i].Mul(NewComplex(T(0), T(2)))
	}
	c, e = ConcurrencePure(psi)
	mustOK(t, e)
	requireProperty(t, closeTo(c, T(1), 64), "phase and scale")
	product := zeros[T](6)
	product[1] = ComplexOne[T]()
	c, e = IConcurrence(2, 3, product)
	mustOK(t, e)
	requireProperty(t, closeTo(c, T(0), 64), "product")
	for _, f := range []func([]Complex[T], []Complex[T]) (T, error){Concurrence[T], EntanglementOfFormation[T]} {
		rho := zeros[T](16)
		rho[0] = ComplexOne[T]()
		_, e = f(rho, nil)
		expectInput(t, e, "work")
		_, e = f(rho[:15], nil)
		expectInput(t, e, "rho")
		rho[0].Re = -1
		_, e = f(rho, zeros[T](64))
		expectInput(t, e, "rho")
	}
	for _, dims := range [][2]int{{0, 1}, {2, 0}, {64, 2}} {
		_, e := IConcurrence[T](dims[0], dims[1], nil)
		name := "db"
		if dims[0] == 0 {
			name = "da"
		}
		expectInput(t, e, name)
	}
	_, e = ConcurrencePure(zeros[T](4))
	expectInput(t, e, "psi")
}

// Given the same states in both precisions, when concurrence and formation run, then they agree.
func TestConcurrencePrecisionAgreement(t *testing.T) {
	for _, p := range []float64{0, .25, .5, .75, 1} {
		rho := zeros[float64](16)
		for i := range 4 {
			rho[i*4+i] = ComplexReal((1 - p) / 4)
		}
		rho[5].Re += p * .5
		rho[10].Re += p * .5
		rho[6], rho[9] = ComplexReal(-p*.5), ComplexReal(-p*.5)
		r32 := zeros[float32](16)
		for i, z := range rho {
			r32[i] = NewComplex(float32(z.Re), float32(z.Im))
		}
		c, e := Concurrence(rho, zeros[float64](64))
		mustOK(t, e)
		c32, e := Concurrence(r32, zeros[float32](64))
		mustOK(t, e)
		f, e := EntanglementOfFormation(rho, zeros[float64](64))
		mustOK(t, e)
		f32, e := EntanglementOfFormation(r32, zeros[float32](64))
		mustOK(t, e)
		requireProperty(t, closeTo(c32, float32(c), 256) && closeTo(f32, float32(f), 256), "precision agreement")
	}
}
