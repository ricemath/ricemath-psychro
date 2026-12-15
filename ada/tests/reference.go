// Counts follow the Go reader; math values use the Go standard library.
package main
import (
 "encoding/json"
 "bufio"
 "math"
 "os"
 "path/filepath"
)
func check(err error) { if err != nil { panic(err) } }
func main() {
 counts, values := map[string]int{}, []map[string]float64{}
 paths, err := filepath.Glob("tests/fixtures/*/*.jsonl")
 check(err)
 for _, path := range paths {
  f, err := os.Open(path)
  check(err)
  scanner := bufio.NewScanner(f)
  counts[path] = -1 // The first object is the header; fixture rows are not blank.
  for scanner.Scan() { if len(scanner.Bytes()) > 0 { counts[path]++ } }
  check(scanner.Err())
  check(f.Close())
 }
 for _, x := range []float64{0.1, 0.3, 0.5, 0.8, 1, 25, 50} {
  values = append(values, map[string]float64{
   "x": x, "exp": math.Exp(x), "ln": math.Log(x), "pow": math.Pow(x, 0.5),
   "exp32": float64(float32(math.Exp(float64(float32(x))))),
   "ln32": float64(float32(math.Log(float64(float32(x))))),
   "pow32": float64(float32(math.Pow(float64(float32(x)), 0.5))),
  })
 }
 config, err := os.ReadFile("wasm/replay-config.json")
 check(err)
 check(json.NewEncoder(os.Stdout).Encode(map[string]any{"counts": counts, "math": values, "config": json.RawMessage(config)}))
}
