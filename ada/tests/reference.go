// Reference counts and values come from the existing Go reader and standard math.
package main

import (
 "encoding/json"
 "math"
 "os"
 "ricemath.local/psychro/internal/fixture"
)

func main() {
 paths, err := fixture.Files("tests/fixtures")
 if err != nil { panic(err) }
 counts := map[string]int{}
 for _, path := range paths {
  _, rows, err := fixture.ReadJSONL(path)
  if err != nil { panic(err) }
  counts[path] = len(rows)
 }
 values := []map[string]float64{}
 for _, x := range []float64{0.1, 0.3, 0.5, 0.8, 1, 25, 50} {
  sample := map[string]float64{"x": x}
  for name, f := range map[string]func(float64) float64{"exp": math.Exp, "ln": math.Log, "pow": func(x float64) float64 { return math.Pow(x, 0.5) }} {
   sample[name] = f(x)
   sample[name+"32"] = float64(float32(f(float64(float32(x)))))
  }
  values = append(values, sample)
 }
 if err := json.NewEncoder(os.Stdout).Encode(map[string]any{"counts": counts, "math": values}); err != nil { panic(err) }
}
