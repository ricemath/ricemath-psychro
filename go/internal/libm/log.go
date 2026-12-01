/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunSoft, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

// Ported from libm 0.2.16 src/math/log.rs (FreeBSD e_log.c).
// Explicit float64 conversions prevent fused multiply-add and preserve Rust bits.

package libm

import "math"

const (
	lg1 = 6.666666666666735130e-01
	lg2 = 3.999999999940941908e-01
	lg3 = 2.857142874366239149e-01
	lg4 = 2.222219843214978396e-01
	lg5 = 1.818357216161805012e-01
	lg6 = 1.531383769920937332e-01
	lg7 = 1.479819860511658591e-01
)

// Log returns the natural logarithm of x, with libm 0.2.16 result bits.
//
//nolint:gocritic // Preserve the branch structure of the libm routine.
func Log(x float64) float64 {
	x1p54 := math.Float64frombits(0x4350000000000000)
	ui := math.Float64bits(x)
	hx := uint32(ui >> 32)
	var k int32
	if hx < 0x00100000 || hx>>31 != 0 {
		if ui<<1 == 0 {
			return -1 / (x * x)
		}
		if hx>>31 != 0 {
			zero := 0.0
			return (x - x) / zero
		}
		k -= 54
		x *= x1p54
		ui = math.Float64bits(x)
		hx = uint32(ui >> 32)
	} else if hx >= 0x7ff00000 {
		return x
	} else if hx == 0x3ff00000 && ui<<32 == 0 {
		return 0
	}
	hx += 0x3ff00000 - 0x3fe6a09e
	k += int32(hx>>20) - 0x3ff
	hx = (hx & 0x000fffff) + 0x3fe6a09e
	ui = uint64(hx)<<32 | (ui & 0xffffffff)
	x = math.Float64frombits(ui)
	f := x - 1.0
	hfsq := float64(0.5 * f * f)
	s := f / (2.0 + f)
	z := s * s
	w := z * z
	t1 := float64(w * (lg2 + float64(w*(lg4+float64(w*lg6)))))
	t2 := float64(z * (lg1 + float64(w*(lg3+float64(w*(lg5+float64(w*lg7)))))))
	r := t2 + t1
	dk := float64(k)
	return float64(s*(hfsq+r)) + float64(dk*ln2lo) - hfsq + f + float64(dk*ln2hi)
}
