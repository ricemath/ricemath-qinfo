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
			t.Logf("%s %s %+v", path, name, r)
		}
	}
	if total != 65 {
		t.Fatal(total)
	}
}
