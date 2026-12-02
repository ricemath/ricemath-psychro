//go:build cgo

package psychrocgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/generated
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_psychro_capi.a -ldl -lpthread -lm
#include "replay_table.h"

// Go cannot call a C function pointer, so these helpers call entry i of the table.
static int rm_go_count(void) { return (int)(sizeof rm_replay_table / sizeof rm_replay_table[0]); }
static const char *rm_go_name(int i) { return rm_replay_table[i].name; }
static const char *rm_go_unit(int i) { return rm_replay_table[i].unit; }
static const char *rm_go_precision(int i) { return rm_replay_table[i].precision; }
static int rm_go_inputs(int i) { return rm_replay_table[i].n_in; }
static int rm_go_outputs(int i) { return rm_replay_table[i].n_out; }
static int32_t rm_go_call64(int i, const double *in, double *out) { return rm_replay_table[i].f64(in, out); }
static int32_t rm_go_call32(int i, const float *in, float *out) { return rm_replay_table[i].f32(in, out); }
*/
import "C"

import (
	"fmt"

	psychro "github.com/ricemath/ricemath-psychro-rust/go"
)

// CallError is an error code of the C library.
type CallError struct {
	Kind       psychro.ErrorKind
	InputIndex int // The index of the input at fault, or -1 when no input is named.
}

func (e *CallError) Error() string {
	if e.InputIndex < 0 {
		return fmt.Sprintf("C library error: %s", e.Kind)
	}
	return fmt.Sprintf("C library error: %s, input %d", e.Kind, e.InputIndex)
}

// Is reports whether target is the psychro sentinel of the kind of e.
func (e *CallError) Is(target error) bool {
	sentinels := [...]error{psychro.ErrOutOfRange, psychro.ErrInconsistentInputs, psychro.ErrNoConvergence, psychro.ErrNonFinite}
	return e.Kind >= psychro.OutOfRange && int(e.Kind) < len(sentinels) && target == sentinels[e.Kind]
}

// decode turns a C return code into an error. Kinds 1 to 4 of the C library are
// the kinds OutOfRange to NonFinite of psychro.
func decode(code int32) error {
	if code == 0 {
		return nil
	}
	kind := int(code & 0xff)
	if kind < 1 || kind > 4 {
		return fmt.Errorf("C library error code %d", code)
	}
	return &CallError{Kind: psychro.ErrorKind(kind - 1), InputIndex: int(code>>8) - 1}
}

type entry struct{ index, inputs, outputs int }

// entries maps "name/unit/precision" to the entry of the table. It is written once at init.
var entries = func() map[string]entry {
	m := map[string]entry{}
	for i := 0; i < int(C.rm_go_count()); i++ {
		key := C.GoString(C.rm_go_name(C.int(i))) + "/" + C.GoString(C.rm_go_unit(C.int(i))) + "/" + C.GoString(C.rm_go_precision(C.int(i)))
		m[key] = entry{i, int(C.rm_go_inputs(C.int(i))), int(C.rm_go_outputs(C.int(i)))}
	}
	return m
}()

func find(name, unit, precision string, count int) (entry, error) {
	e, found := entries[name+"/"+unit+"/"+precision]
	if !found {
		return e, fmt.Errorf("no C function %s for unit %q and precision %s", name, unit, precision)
	}
	if e.inputs != count {
		return e, fmt.Errorf("%s takes %d inputs, got %d", name, e.inputs, count)
	}
	return e, nil
}

// Call calls the double-precision C function name for unit "si" or "ip". The inputs are
// in the order of the C declaration. It returns the outputs in that order.
func Call(name, unit string, in []float64) ([]float64, error) {
	e, err := find(name, unit, "f64", len(in))
	if err != nil {
		return nil, err
	}
	out := make([]float64, e.outputs)
	if len(in) == 0 || len(out) == 0 {
		return nil, fmt.Errorf("%s has no inputs or no outputs", name)
	}
	if err := decode(int32(C.rm_go_call64(C.int(e.index), (*C.double)(&in[0]), (*C.double)(&out[0])))); err != nil {
		return nil, err
	}
	return out, nil
}

// Call32 is Call for the single-precision C function.
func Call32(name, unit string, in []float32) ([]float32, error) {
	e, err := find(name, unit, "f32", len(in))
	if err != nil {
		return nil, err
	}
	out := make([]float32, e.outputs)
	if len(in) == 0 || len(out) == 0 {
		return nil, fmt.Errorf("%s has no inputs or no outputs", name)
	}
	if err := decode(int32(C.rm_go_call32(C.int(e.index), (*C.float)(&in[0]), (*C.float)(&out[0])))); err != nil {
		return nil, err
	}
	return out, nil
}

// SatVapPresSI is sat_vap_pres in SI units, called without the table.
func SatVapPresSI(t float64) (float64, error) {
	var out [1]float64
	if err := decode(int32(C.rm_psychro_sat_vap_pres_si(C.double(t), (*C.double)(&out[0])))); err != nil {
		return 0, err
	}
	return out[0], nil
}

// TWetBulbFromRelHumSI is t_wet_bulb_from_rel_hum in SI units, called without the table.
func TWetBulbFromRelHumSI(t, rh, p float64) (float64, error) {
	var out [1]float64
	if err := decode(int32(C.rm_psychro_t_wet_bulb_from_rel_hum_si(C.double(t), C.double(rh), C.double(p), (*C.double)(&out[0])))); err != nil {
		return 0, err
	}
	return out[0], nil
}
