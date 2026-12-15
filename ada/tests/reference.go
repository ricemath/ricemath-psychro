// Reference counts use the Go reader's JSON decoder algorithm and standard math.
package main

import (
	"encoding/json"
	"fmt"
	"io"
	"math"
	"os"
	"path/filepath"
)

func main() {
	counts := map[string]int{}
	for _, route := range []string{"oracle", "psychrolib", "table", "coolprop"} {
		paths, err := filepath.Glob("tests/fixtures/" + route + "/*.jsonl")
		if err != nil {
			panic(err)
		}
		for _, path := range paths {
			f, err := os.Open(path)
			if err != nil {
				panic(err)
			}
			d := json.NewDecoder(f)
			d.UseNumber()
			var header map[string]any
			if err := d.Decode(&header); err != nil {
				panic(err)
			}
			if header["header"] == nil {
				panic("missing header")
			}
			counts[path] = 0
			for {
				var row map[string]any
				err := d.Decode(&row)
				if err == io.EOF {
					break
				}
				if err != nil || row == nil {
					panic(fmt.Sprint(path, err))
				}
				counts[path]++
			}
			if err := f.Close(); err != nil {
				panic(err)
			}
		}
	}
	values := []map[string]float64{}
	for _, x := range []float64{0.1, 0.3, 0.5, 0.8, 1, 25, 50} {
		values = append(values, map[string]float64{"exp32": float64(float32(math.Exp(float64(float32(x))))), "ln32": float64(float32(math.Log(float64(float32(x))))), "pow32": float64(float32(math.Pow(float64(float32(x)), 0.5))), "x": x, "exp": math.Exp(x), "ln": math.Log(x), "pow": math.Pow(x, 0.5)})
	}
	if err := json.NewEncoder(os.Stdout).Encode(map[string]any{"counts": counts, "math": values}); err != nil {
		panic(err)
	}
}
