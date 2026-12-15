// Counts follow the Go reader; math values use the Go standard library.
package main
import (
 "encoding/json"
 "io"
 "math"
 "os"
 "path/filepath"
)
func check(err error) { if err != nil { panic(err) } }
func main() {
 counts := map[string]int{}
 paths, err := filepath.Glob("tests/fixtures/*/*.jsonl")
 check(err)
 for _, path := range paths {
  f, err := os.Open(path)
  check(err)
  d := json.NewDecoder(f)
  d.UseNumber()
  counts[path] = -1 // The first object is the header.
  for {
   var row map[string]any
   err := d.Decode(&row)
   if err == io.EOF { break }
   check(err)
   if row == nil { panic("expected object") }
   counts[path]++
  }
  check(f.Close())
 }
 values := []map[string]float64{}
 for _, x := range []float64{0.1, 0.3, 0.5, 0.8, 1, 25, 50} {
  values = append(values, map[string]float64{
   "x": x, "exp": math.Exp(x), "ln": math.Log(x), "pow": math.Pow(x, 0.5),
   "exp32": float64(float32(math.Exp(float64(float32(x))))),
   "ln32": float64(float32(math.Log(float64(float32(x))))),
   "pow32": float64(float32(math.Pow(float64(float32(x)), 0.5))),
  })
 }
 check(json.NewEncoder(os.Stdout).Encode(map[string]any{"counts": counts, "math": values}))
}
