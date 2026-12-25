package layout

import (
	"testing"

	"github.com/bluefrog/screen-splitter/internal/model"
)

func area() model.Rect { return model.Rect{X: 100, Y: 50, W: 1920, H: 1000} }

func TestZonesFillAreaWithoutOverlap(t *testing.T) {
	a := area()
	for _, typ := range Types {
		for n := MinZones; n <= MaxZones; n++ {
			l, _ := Normalize(model.Layout{Type: typ, Count: n, Ratio: 0.6})
			zones := Zones(l, a)
			if len(zones) != n {
				t.Fatalf("%s n=%d: got %d zones", typ, n, len(zones))
			}
			cover := int64(0)
			for _, z := range zones {
				if z.Rect.W <= 0 || z.Rect.H <= 0 {
					t.Fatalf("%s n=%d: degenerate zone %+v", typ, n, z.Rect)
				}
				if z.Rect.X < a.X || z.Rect.Y < a.Y || z.Rect.X+z.Rect.W > a.X+a.W || z.Rect.Y+z.Rect.H > a.Y+a.H {
					t.Fatalf("%s n=%d: zone out of bounds %+v", typ, n, z.Rect)
				}
				cover += int64(z.Rect.W) * int64(z.Rect.H)
				for _, o := range zones {
					if o.Index > z.Index && overlap(z.Rect, o.Rect) {
						t.Fatalf("%s n=%d: zones overlap %+v %+v", typ, n, z.Rect, o.Rect)
					}
				}
			}
			if cover != int64(a.W)*int64(a.H) {
				t.Fatalf("%s n=%d: zones cover %d, want %d", typ, n, cover, int64(a.W)*int64(a.H))
			}
		}
	}
}

func overlap(a, b model.Rect) bool {
	return a.X < b.X+b.W && b.X < a.X+a.W && a.Y < b.Y+b.H && b.Y < a.Y+a.H
}

func TestGridShapes(t *testing.T) {
	a := model.Rect{W: 1600, H: 900}
	cases := []struct {
		n            int
		rowsN, colsN int
	}{
		{2, 1, 2},
		{3, 1, 3},
		{4, 2, 2},
		{6, 2, 3},
		{8, 2, 4},
		{9, 3, 3},
		{16, 4, 4},
	}
	for _, c := range cases {
		r, col := bestGrid(c.n, float64(a.W)/float64(a.H))
		if r != c.rowsN || col != c.colsN {
			t.Errorf("bestGrid(%d) = %dx%d, want %dx%d", c.n, r, col, c.rowsN, c.colsN)
		}
		zones := grid(a, c.n)
		if len(zones) != c.n {
			t.Errorf("grid(%d) produced %d zones", c.n, len(zones))
		}
	}
}

func TestNormalize(t *testing.T) {
	l, err := Normalize(model.Layout{Type: "columns", Count: 99, Ratio: 2})
	if err != nil || l.Count != MaxZones || l.Ratio != 0.8 {
		t.Fatalf("unexpected normalize result: %+v %v", l, err)
	}
	l, _ = Normalize(model.Layout{Type: "rows", Count: 1})
	if l.Count != MinZones {
		t.Fatalf("count not clamped to min: %+v", l)
	}
	if _, err := Normalize(model.Layout{Type: "nope", Count: 4}); err == nil {
		t.Fatal("expected error for unknown type")
	}
}

func TestMainLayoutRatio(t *testing.T) {
	a := model.Rect{W: 1000, H: 500}
	zones := Zones(model.Layout{Type: "main-left", Count: 3, Ratio: 0.6}, a)
	if zones[0].Rect.W != 600 || zones[0].Rect.H != 500 {
		t.Fatalf("main-left main zone: %+v", zones[0].Rect)
	}
	if zones[1].Rect.W != 400 || zones[1].Rect.H != 250 {
		t.Fatalf("main-left side zone: %+v", zones[1].Rect)
	}
	zones = Zones(model.Layout{Type: "main-right", Count: 2, Ratio: 0.7}, a)
	if zones[1].Rect.X != 300 || zones[1].Rect.W != 700 {
		t.Fatalf("main-right main zone: %+v", zones[1].Rect)
	}
	if zones[0].Rect.X != 0 || zones[0].Rect.W != 300 {
		t.Fatalf("main-right side zone: %+v", zones[0].Rect)
	}
	zones = Zones(model.Layout{Type: "main-bottom", Count: 3, Ratio: 0.5}, a)
	if zones[2].Rect.Y != 250 || zones[2].Rect.H != 250 || zones[2].Rect.W != 1000 {
		t.Fatalf("main-bottom main zone: %+v", zones[2].Rect)
	}
	if zones[0].Rect.H != 250 || zones[0].Rect.W != 500 {
		t.Fatalf("main-bottom top zone: %+v", zones[0].Rect)
	}
}
