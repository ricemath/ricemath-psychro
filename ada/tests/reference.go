// Counts follow the Go reader; math values use the Go standard library.
package main
import (
 "encoding/json"
 "bufio"
 "strings"
 "math"
 "os"
 "path/filepath"
)
func check(err error) { if err != nil { panic(err) } }
func main() {
 counts := map[string]int{}
 for _, route := range []string{"oracle", "psychrolib", "table", "coolprop"} {
  paths, err := filepath.Glob("tests/fixtures/" + route + "/*.jsonl")
  check(err)
  for _, path := range paths {
   f, err := os.Open(path)
   check(err)
   scanner := bufio.NewScanner(f)
   counts[path] = -1 // The first object is the header.
   for scanner.Scan() {
    line := scanner.Bytes()
    if strings.TrimSpace(string(line)) == "" { continue }
    var row map[string]any
    check(json.Unmarshal(line, &row))
    if row == nil { panic("expected object") }
    counts[path]++
   }
   check(scanner.Err())
   check(f.Close())
  }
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
 check(json.NewEncoder(os.Stdout).Encode(map[string]any{"counts": counts, "math": values}))
}
