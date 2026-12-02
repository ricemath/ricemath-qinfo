package qinfo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-qinfo-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	match := regexp.MustCompile(`(?m)^version = "([^"]+)"$`).FindSubmatch(data)
	if len(match) != 2 || string(match[1]) != Version {
		t.Fatalf("version mismatch: %q", match)
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-qinfo-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", data)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "rho", Reason: "has the wrong length"}
	noValue := &NoValueError{Reason: "did not converge"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input rho: has the wrong length"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: did not converge"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, nil) {
			t.Fatalf("wrong error identity: %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("wrong error text: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || gotInvalid.Name != invalid.Name || gotInvalid.Reason != invalid.Reason {
		t.Fatal("invalid input fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || gotNoValue.Reason != noValue.Reason {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		t.Run(name, func(t *testing.T) {
			path := filepath.Join("..", "tests", "fixtures", name)
			table, err := fixture.Read(path)
			if err != nil {
				t.Fatal(err)
			}
			data, err := os.ReadFile(path) //nolint:gosec // Path is a fixed repository fixture selected by this test.
			if err != nil {
				t.Fatal(err)
			}
			var header []string
			for _, line := range strings.Split(string(data), "\n") {
				if !strings.HasPrefix(line, "#") {
					header = strings.Split(line, "\t")
					break
				}
			}
			if len(table.Rows) != 505 || !reflect.DeepEqual(table.Columns, header) {
				t.Fatalf("unexpected table: %d rows, %v", len(table.Rows), table.Columns)
			}
			for i, name := range header {
				if table.Col(name) != i {
					t.Fatalf("column %q", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("found absent column")
			}
		})
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n1\t\r\n# end\r\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
		t.Fatalf("lost empty field: %v", table.Rows)
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"0", "-2.5", "1e-30", "nan", "inf", "-inf"} {
		value, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatalf("%q: %v, %v", field, ok, err)
		}
		switch field {
		case "nan":
			if !math.IsNaN(value) {
				t.Fatal("expected NaN")
			}
		case "inf":
			if !math.IsInf(value, 1) {
				t.Fatal("expected positive infinity")
			}
		case "-inf":
			if !math.IsInf(value, -1) {
				t.Fatal("expected negative infinity")
			}
		default:
			values, err := fixture.Floats(field+";"+field, ";")
			if err != nil || len(values) != 2 || math.Float64bits(values[0]) != math.Float64bits(value) || math.Float64bits(values[1]) != math.Float64bits(value) {
				t.Fatalf("list %q: %v, %v", field, values, err)
			}
		}
	}
}

func TestFixtureMissingAndInvalidNumbers(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing scalar")
	}
	if values, err := fixture.Floats("-", ";"); len(values) != 0 || err != nil {
		t.Fatal("missing list")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted bad scalar")
	}
	for _, field := range []string{"1;bad", "1;-", "1;"} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("accepted bad list %q", field)
		}
	}
	values, err := fixture.Floats("1,2", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
		t.Fatalf("custom separator: %v, %v", values, err)
	}
}
