/*
 * ====================================================
 * Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
 *
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

// Package libm implements portable transcendental functions with libm result bits.
// Ported from libm 0.2.16 src/math/exp.rs (FreeBSD e_exp.c).
// Explicit float64 conversions prevent fused multiply-add and preserve Rust bits.
// scalbn specializes src/math/generic/scalbn.rs for binary64.
package libm

import "math"

const (
	ln2hi  = 6.93147180369123816490e-01
	ln2lo  = 1.90821492927058770002e-10
	invln2 = 1.44269504088896338700e+00
	p1     = 1.66666666666666019037e-01
	p2     = -2.77777777770155933842e-03
	p3     = 6.61375632143793436117e-05
	p4     = -1.65339022054652515390e-06
	p5     = 4.13813679705723846039e-08
)

// Exp returns e raised to x, with libm 0.2.16 result bits.
//
//nolint:gocritic // Preserve the branch structure of the libm routine.
func Exp(x float64) float64 {
	x1p1023 := math.Float64frombits(0x7fe0000000000000)
	hx := uint32(math.Float64bits(x) >> 32)
	sign := int32(hx >> 31)
	hx &= 0x7fffffff
	if hx >= 0x4086232b {
		if math.IsNaN(x) {
			return x
		}
		if x > 709.782712893383973096 {
			return x * x1p1023
		}
		if x < -708.39641853226410622 {
			// Rust also forces an underflow flag here; Go has no floating exception flags.
			if x < -745.13321910194110842 {
				return 0
			}
		}
	}
	var k int32
	var hi, lo float64
	if hx > 0x3fd62e42 {
		if hx >= 0x3ff0a2b2 {
			half := [2]float64{0.5, -0.5}
			k = int32(float64(invln2*x) + half[sign])
		} else {
			k = 1 - sign - sign
		}
		hi = x - float64(float64(k)*ln2hi)
		lo = float64(float64(k) * ln2lo)
		x = hi - lo
	} else if hx > 0x3e300000 {
		hi = x
	} else {
		// Rust also forces an inexact flag here.
		return 1 + x
	}
	xx := x * x
	c := x - float64(xx*(p1+float64(xx*(p2+float64(xx*(p3+float64(xx*(p4+float64(xx*p5)))))))))
	y := 1 + (float64(float64(x*c)/(2-c)) - lo + hi)
	if k == 0 {
		return y
	}
	return scalbn(y, k)
}

// scalbn scales x by 2^n without double rounding at the subnormal boundary.
func scalbn(x float64, n int32) float64 {
	fExpMax := math.Float64frombits(0x7fe0000000000000)
	fExpMin := math.Float64frombits(0x0010000000000000)
	fPowSubnorm := math.Float64frombits(0x4340000000000000)
	if n > 1023 {
		x *= fExpMax
		n -= 1023
		if n > 1023 {
			x *= fExpMax
			n -= 1023
			if n > 1023 {
				n = 1023
			}
		}
	} else if n < -1022 {
		mul := fExpMin * fPowSubnorm
		x *= mul
		n += 969
		if n < -1022 {
			x *= mul
			n += 969
			if n < -1022 {
				n = -1022
			}
		}
	}
	scale := math.Float64frombits(uint64(1023+n) << 52)
	return x * scale
}
