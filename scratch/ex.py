Q0 = "rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}"
QM = "rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}"
QP = "rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}"
BELL = "rho := make([]qinfo.Complex[float64], 16)\nrho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5"
KET = "psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}"
ID = "kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}"
CHOI = ID + "\nchoi := make([]qinfo.Complex[float64], 16)\nif err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {\n\tpanic(err)\n}"
PR2 = 'fmt.Printf("%.6g %.6g\\n", '
PR1 = 'fmt.Printf("%.6g\\n", '


def chk(call, rest):
    return call + "\nif err != nil {\n\tpanic(err)\n}\n" + rest


def one(call, rest):
    return "if err := " + call + "; err != nil {\n\tpanic(err)\n}\n" + rest


def mk(name, n):
    return f"{name} := make([]qinfo.Complex[float64], {n})\n"


EX = {}
EX["blochvector"] = QP + "\n" + chk("r, err := qinfo.BlochVector(rho)", 'fmt.Printf("%.6g %.6g %.6g\\n", r[0], r[1], r[2])')
EX["densityfrombloch"] = "r := [3]float64{0, 0, 1}\n" + mk("out", 4) + one("qinfo.DensityFromBloch(r, out)", PR2 + "out[0].Re, out[3].Re)")
EX["pauliexpectation"] = QP + "\n" + chk("x, err := qinfo.PauliExpectation([]qinfo.Pauli{qinfo.PauliX}, rho)", PR1 + "x)")
EX["gellmannvector"] = Q0 + "\nout := make([]float64, 3)\n" + one("qinfo.GellMannVector(2, rho, out)", 'fmt.Printf("%.6g %.6g %.6g\\n", out[0], out[1], out[2])')
EX["densityfromgellmann"] = "r := []float64{0, 0, 1}\n" + mk("out", 4) + one("qinfo.DensityFromGellMann(2, r, out)", PR2 + "out[0].Re, out[3].Re)")
KR = 'fmt.Printf("%d operators; first entry %.6g\\n", n, out[0].Re)'
EX["qubitchannelkraus"] = mk("out", 16) + chk("n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.25, out)", KR)
EX["paulichannelkraus"] = mk("out", 16) + chk("n, err := qinfo.PauliChannelKraus(0.1, 0.2, 0.3, out)", KR)
EX["generalizedamplitudedampingkraus"] = mk("out", 16) + chk("n, err := qinfo.GeneralizedAmplitudeDampingKraus(0.3, 0.5, out)", KR)
EX["applykraus"] = ID + "\n" + Q0 + "\n" + mk("out", 4) + mk("work", 16) + one("qinfo.ApplyKraus(2, kraus, rho, out, work)", PR2 + "out[0].Re, out[3].Re)")
EX["depolarize"] = Q0 + "\n" + mk("out", 4) + one("qinfo.Depolarize(2, 0.5, rho, out)", PR2 + "out[0].Re, out[3].Re)")
EX["processfidelity"] = ID + "\ntarget := kraus\n" + chk("f, err := qinfo.ProcessFidelity(2, kraus, target)", PR1 + "f)")
EX["averagegatefidelity"] = ID + "\ntarget := kraus\n" + chk("f, err := qinfo.AverageGateFidelity(2, kraus, target)", PR1 + "f)")
EX["kron"] = Q0 + "\n" + mk("out", 16) + one("qinfo.Kron(2, rho, 2, rho, out)", PR2 + "out[0].Re, out[15].Re)")
EX["partialtrace"] = BELL + "\n" + mk("out", 4) + one("qinfo.PartialTrace(2, 2, qinfo.SubsystemA, rho, out)", PR2 + "out[0].Re, out[3].Re)")
EX["partialtracemulti"] = BELL + "\n" + mk("out", 16) + chk("n, err := qinfo.PartialTraceMulti([]int{2, 2}, []bool{true, false}, rho, out)", 'fmt.Printf("%d %.6g %.6g\\n", n, out[0].Re, out[3].Re)')
EX["permutesubsystems"] = BELL + "\n" + mk("out", 16) + one("qinfo.PermuteSubsystems([]int{2, 2}, []int{1, 0}, rho, out)", PR2 + "out[0].Re, out[15].Re)")
EX["concurrencepure"] = KET + "\n" + chk("c, err := qinfo.ConcurrencePure(psi)", PR1 + "c)")
EX["iconcurrence"] = KET + "\n" + chk("c, err := qinfo.IConcurrence(2, 2, psi)", PR1 + "c)")
EX["concurrence"] = BELL + "\n" + mk("work", 64) + chk("c, err := qinfo.Concurrence(rho, work)", PR1 + "c)")
EX["entanglementofformation"] = BELL + "\n" + mk("work", 64) + chk("e, err := qinfo.EntanglementOfFormation(rho, work)", PR1 + "e)")
EX["partialtranspose"] = BELL + "\n" + mk("out", 16) + one("qinfo.PartialTranspose(2, 2, qinfo.SubsystemB, rho, out)", PR2 + "out[0].Re, out[5].Re)")
EX["negativity"] = BELL + "\n" + mk("work", 64) + chk("n, err := qinfo.Negativity(2, 2, rho, work)", PR1 + "n)")
EX["lognegativity"] = BELL + "\n" + mk("work", 64) + chk("n, err := qinfo.LogNegativity(2, 2, rho, work)", PR1 + "n)")
EX["realign"] = BELL + "\n" + mk("out", 16) + one("qinfo.Realign(2, 2, rho, out)", PR2 + "out[0].Re, out[5].Re)")
EX["ccnrnorm"] = BELL + "\n" + mk("work", 64) + chk("n, err := qinfo.CcnrNorm(2, 2, rho, work)", PR1 + "n)")
TWO = Q0 + "\nsigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}\n" + mk("work", 64)
EX["fidelity"] = TWO + chk("f, err := qinfo.Fidelity(2, rho, sigma, work)", PR1 + "f)")
EX["tracedistance"] = TWO + chk("t, err := qinfo.TraceDistance(2, rho, sigma, work)", PR1 + "t)")
EX["buresdistance"] = TWO + chk("b, err := qinfo.BuresDistance(2, rho, sigma, work)", PR1 + "b)")
EX["hilbertschmidtdistance"] = TWO.replace(mk("work", 64), "") + chk("h, err := qinfo.HilbertSchmidtDistance(2, rho, sigma)", PR1 + "h)")
EX["jensenshannondivergence"] = TWO + chk("j, err := qinfo.JensenShannonDivergence(2, rho, sigma, work)", PR1 + "j)")
A2 = "a := []qinfo.Complex[float64]{{Re: 2}, {}, {}, {Re: 1}}\n"
EX["hermitianeigenvalues"] = A2 + "values := make([]float64, 2)\n" + mk("work", 16) + one("qinfo.HermitianEigenvalues(2, a, values, work)", PR2 + "values[0], values[1])")
EX["hermitianeigen"] = A2 + "values := make([]float64, 2)\n" + mk("vectors", 4) + mk("work", 16) + one("qinfo.HermitianEigen(2, a, values, vectors, work)", PR2 + "values[0], values[1])")
EX["psdsqrt"] = "a := []qinfo.Complex[float64]{{Re: 4}, {}, {}, {Re: 1}}\n" + mk("out", 4) + mk("work", 16) + one("qinfo.PsdSqrt(2, a, out, work)", PR2 + "out[0].Re, out[3].Re)")
EX["shannonentropy"] = "p := []float64{0.5, 0.5}\n" + chk("h, err := qinfo.ShannonEntropy(p)", 'fmt.Printf("%.6g bits\\n", h)')
BITS = 'fmt.Printf("%.6g bits\\n", s)'
EX["vonneumannentropy"] = QM + "\n" + mk("work", 64) + chk("s, err := qinfo.VonNeumannEntropy(2, rho, work)", BITS)
EX["renyientropy"] = QM + "\n" + mk("work", 64) + chk("s, err := qinfo.RenyiEntropy(2, 2, rho, work)", BITS)
EX["relativeentropy"] = Q0 + "\nsigma := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}\n" + mk("work", 64) + chk("s, err := qinfo.RelativeEntropy(2, rho, sigma, work)", BITS)
EX["conditionalentropy"] = BELL + "\n" + mk("work", 128) + chk("s, err := qinfo.ConditionalEntropy(2, 2, rho, work)", BITS)
EX["mutualinformation"] = BELL + "\n" + mk("work", 128) + chk("s, err := qinfo.MutualInformation(2, 2, rho, work)", BITS)
EX["haarstate"] = "normals := []float64{1, 0, 0, 0}\n" + mk("out", 2) + one("qinfo.HaarState(2, normals, out)", PR2 + "out[0].Re, out[1].Re)")
EX["haarunitary"] = "normals := []float64{1, 0, 0, 0, 0, 0, 1, 0}\n" + mk("out", 4) + one("qinfo.HaarUnitary(2, normals, out)", PR2 + "out[0].Re, out[3].Re)")
EX["choifromkraus"] = ID + "\n" + mk("out", 16) + one("qinfo.ChoiFromKraus(2, kraus, out)", PR2 + "out[0].Re, out[3].Re)")
EX["superoperatorfromkraus"] = ID + "\n" + mk("out", 16) + one("qinfo.SuperoperatorFromKraus(2, kraus, out)", PR2 + "out[0].Re, out[5].Re)")
EX["ptmfromkraus"] = ID + "\nout := make([]float64, 16)\n" + mk("work", 16) + one("qinfo.PtmFromKraus(1, kraus, out, work)", PR2 + "out[0], out[3])")
EX["krausfromchoi"] = CHOI + "\n" + mk("out", 16) + mk("work", 64) + chk("n, err := qinfo.KrausFromChoi(2, choi, out, work)", 'fmt.Printf("%d operator\\n", n)')
EX["superoperatorfromchoi"] = CHOI + "\n" + mk("out", 16) + one("qinfo.SuperoperatorFromChoi(2, choi, out)", PR2 + "out[0].Re, out[5].Re)")
EX["choifromsuperoperator"] = ID + "\n" + mk("superop", 16) + one("qinfo.SuperoperatorFromKraus(2, kraus, superop)", mk("out", 16) + one("qinfo.ChoiFromSuperoperator(2, superop, out)", PR2 + "out[0].Re, out[3].Re)"))
EX["tracepreservingdefect"] = CHOI + "\n" + chk("x, err := qinfo.TracePreservingDefect(2, choi)", PR1 + "x)")
EX["unitaldefect"] = CHOI + "\n" + chk("x, err := qinfo.UnitalDefect(2, choi)", PR1 + "x)")
EX["stinespringfromkraus"] = ID + "\n" + mk("out", 4) + chk("n, err := qinfo.StinespringFromKraus(2, kraus, out)", 'fmt.Printf("%d operator; first entry %.6g\\n", n, out[0].Re)')
EX["krausfromstinespring"] = "v := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}\n" + mk("out", 4) + one("qinfo.KrausFromStinespring(2, 1, v, out)", PR2 + "out[0].Re, out[3].Re)")
EX["complementarychannel"] = ID + "\n" + Q0 + "\n" + mk("out", 1) + mk("work", 4) + chk("n, err := qinfo.ComplementaryChannel(2, kraus, rho, out, work)", 'fmt.Printf("%d %.6g\\n", n, out[0].Re)')
EX["densityfromket"] = "ket := []qinfo.Complex[float64]{{Re: 1}, {}}\n" + mk("out", 4) + one("qinfo.DensityFromKet(2, ket, out)", PR2 + "out[0].Re, out[3].Re)")
EX["purity"] = QM + "\n" + chk("p, err := qinfo.Purity(2, rho)", PR1 + "p)")
