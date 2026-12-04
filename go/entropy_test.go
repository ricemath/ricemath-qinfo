package qinfo

import "testing"

// Given generated entropy rows, when APIs run, then O/X bounds and named errors hold in both precisions.
func TestConditionalEntropyMutualInformationEntropyReplay(t *testing.T) {
	entropyReplay[float64](t)
	entropyReplay[float32](t)
}

func entropyReplay[T Float](t *testing.T) {
	total := 0
	for group, path := range []string{replayPath[T](), dataPath[T]("bipartite_entropy")} {
		for _, name := range [][]string{{"shannon_entropy", "von_neumann_entropy", "renyi_entropy", "relative_entropy"}, {"conditional_entropy", "mutual_information"}}[group] {
			r := replay(t, path, name, func(_ string, i []int, a []T) ([]T, error) {
				var y T
				var e error
				w := zeros[T](3 * MaxDim * MaxDim)
				switch name {
				case "shannon_entropy":
					y, e = ShannonEntropy(a)
				case "von_neumann_entropy":
					y, e = VonNeumannEntropy(i[0], cm(a), w)
				case "renyi_entropy":
					y, e = RenyiEntropy(i[0], a[0], cm(a[1:]), w)
				case "relative_entropy":
					r, s := split(a, 2*i[0]*i[0])
					y, e = RelativeEntropy(i[0], cm(r), cm(s), w)
				case "conditional_entropy":
					y, e = ConditionalEntropy(i[0], i[1], cm(a), w[:i[2]])
				case "mutual_information":
					y, e = MutualInformation(i[0], i[1], cm(a), w[:i[2]])
				}
				return []T{y}, e
			})
			total += r.rows
			t.Logf("%s %s %+v", path, name, r)
		}
	}
	if total != 136 {
		t.Fatal(total)
	}
}
