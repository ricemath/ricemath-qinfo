package main

import (
	"fmt"

	qinfo "ricemath.com/qinfo"
)

func ex0() {
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	r, err := qinfo.BlochVector(rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex1() {
	r := [3]float64{0, 0, 1}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.DensityFromBloch(r, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex2() {
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	x, err := qinfo.PauliExpectation([]qinfo.Pauli{qinfo.PauliX}, rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", x)
}

func ex3() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]float64, 3)
	if err := qinfo.GellMannVector(2, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g %.6g\n", out[0], out[1], out[2])
}

func ex4() {
	r := []float64{0, 0, 1}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.DensityFromGellMann(2, r, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex5() {
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.25, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d operators; first entry %.6g\n", n, out[0].Re)
}

func ex6() {
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.PauliChannelKraus(0.1, 0.2, 0.3, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d operators; first entry %.6g\n", n, out[0].Re)
}

func ex7() {
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.GeneralizedAmplitudeDampingKraus(0.3, 0.5, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d operators; first entry %.6g\n", n, out[0].Re)
}

func ex8() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ApplyKraus(2, kraus, rho, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex9() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.Depolarize(2, 0.5, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex10() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	target := kraus
	f, err := qinfo.ProcessFidelity(2, kraus, target)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", f)
}

func ex11() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	target := kraus
	f, err := qinfo.AverageGateFidelity(2, kraus, target)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", f)
}

func ex12() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.Kron(2, rho, 2, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[15].Re)
}

func ex13() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.PartialTrace(2, 2, qinfo.SubsystemA, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex14() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.PartialTraceMulti([]int{2, 2}, []bool{true, false}, rho, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d %.6g %.6g\n", n, out[0].Re, out[3].Re)
}

func ex15() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.PermuteSubsystems([]int{2, 2}, []int{1, 0}, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[15].Re)
}

func ex16() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	c, err := qinfo.Concurrence(rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", c)
}

func ex17() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	e, err := qinfo.EntanglementOfFormation(rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", e)
}

func ex18() {
	psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
	c, err := qinfo.ConcurrencePure(psi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", c)
}

func ex19() {
	psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
	c, err := qinfo.IConcurrence(2, 2, psi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", c)
}

func ex20() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.PartialTranspose(2, 2, qinfo.SubsystemB, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
}

func ex21() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	n, err := qinfo.Negativity(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", n)
}

func ex22() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	n, err := qinfo.LogNegativity(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", n)
}

func ex23() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.Realign(2, 2, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
}

func ex24() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	n, err := qinfo.CcnrNorm(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", n)
}

func ex25() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 64)
	f, err := qinfo.Fidelity(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", f)
}

func ex26() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 64)
	t, err := qinfo.TraceDistance(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", t)
}

func ex27() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 64)
	b, err := qinfo.BuresDistance(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", b)
}

func ex28() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	h, err := qinfo.HilbertSchmidtDistance(2, rho, sigma)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", h)
}

func ex29() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 64)
	j, err := qinfo.JensenShannonDivergence(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", j)
}

func ex30() {
	a := []qinfo.Complex[float64]{{Re: 2}, {}, {}, {Re: 1}}
	values := make([]float64, 2)
	work := make([]qinfo.Complex[float64], 16)
	if err := qinfo.HermitianEigenvalues(2, a, values, work); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", values[0], values[1])
}

func ex31() {
	a := []qinfo.Complex[float64]{{Re: 2}, {}, {}, {Re: 1}}
	values := make([]float64, 2)
	vectors := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 16)
	if err := qinfo.HermitianEigen(2, a, values, vectors, work); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", values[0], values[1])
}

func ex32() {
	a := []qinfo.Complex[float64]{{Re: 4}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 16)
	if err := qinfo.PsdSqrt(2, a, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex33() {
	p := []float64{0.5, 0.5}
	h, err := qinfo.ShannonEntropy(p)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g bits\n", h)
}

func ex34() {
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 64)
	s, err := qinfo.VonNeumannEntropy(2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g bits\n", s)
}

func ex35() {
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 64)
	s, err := qinfo.RenyiEntropy(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g bits\n", s)
}

func ex36() {
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	work := make([]qinfo.Complex[float64], 64)
	s, err := qinfo.RelativeEntropy(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g bits\n", s)
}

func ex37() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 128)
	s, err := qinfo.ConditionalEntropy(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g bits\n", s)
}

func ex38() {
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 128)
	s, err := qinfo.MutualInformation(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g bits\n", s)
}

func ex39() {
	normals := []float64{1, 0, 0, 0}
	out := make([]qinfo.Complex[float64], 2)
	if err := qinfo.HaarState(2, normals, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[1].Re)
}

func ex40() {
	normals := []float64{1, 0, 0, 1, 0, 0, 0, 0}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.HaarUnitary(2, normals, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex41() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex42() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.SuperoperatorFromKraus(2, kraus, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
}

func ex43() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]float64, 16)
	work := make([]qinfo.Complex[float64], 16)
	if err := qinfo.PtmFromKraus(1, kraus, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0], out[3])
}

func ex44() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	out := make([]qinfo.Complex[float64], 16)
	work := make([]qinfo.Complex[float64], 64)
	n, err := qinfo.KrausFromChoi(2, choi, out, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d operator\n", n)
}

func ex45() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.SuperoperatorFromChoi(2, choi, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
}

func ex46() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	superop := make([]qinfo.Complex[float64], 16)
	if err := qinfo.SuperoperatorFromKraus(2, kraus, superop); err != nil {
		panic(err)
	}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromSuperoperator(2, superop, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex47() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	x, err := qinfo.TracePreservingDefect(2, choi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", x)
}

func ex48() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	x, err := qinfo.UnitalDefect(2, choi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", x)
}

func ex49() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 4)
	n, err := qinfo.StinespringFromKraus(2, kraus, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d operator; first entry %.6g\n", n, out[0].Re)
}

func ex50() {
	v := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.KrausFromStinespring(2, 1, v, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex51() {
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 1)
	work := make([]qinfo.Complex[float64], 4)
	n, err := qinfo.ComplementaryChannel(2, kraus, rho, out, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d %.6g\n", n, out[0].Re)
}

func ex52() {
	ket := []qinfo.Complex[float64]{{Re: 1}, {}}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.DensityFromKet(2, ket, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
}

func ex53() {
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	p, err := qinfo.Purity(2, rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", p)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
	fmt.Println("=== 42")
	ex42()
	fmt.Println("=== 43")
	ex43()
	fmt.Println("=== 44")
	ex44()
	fmt.Println("=== 45")
	ex45()
	fmt.Println("=== 46")
	ex46()
	fmt.Println("=== 47")
	ex47()
	fmt.Println("=== 48")
	ex48()
	fmt.Println("=== 49")
	ex49()
	fmt.Println("=== 50")
	ex50()
	fmt.Println("=== 51")
	ex51()
	fmt.Println("=== 52")
	ex52()
	fmt.Println("=== 53")
	ex53()
}
