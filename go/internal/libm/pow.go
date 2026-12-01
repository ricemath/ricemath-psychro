/*
 * ====================================================
 * Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
 *
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

// Ported from libm 0.2.16 src/math/pow.rs (FreeBSD e_pow.c).
// Explicit float64 conversions prevent fused multiply-add, preserving Rust bits.

package libm

import "math"

const (
	powL1     = 5.99999999999994648725e-01
	powL2     = 4.28571428578550184252e-01
	powL3     = 3.33333329818377432918e-01
	powL4     = 2.72728123808534006489e-01
	powL5     = 2.30660745775561754067e-01
	powL6     = 2.06975017800338417784e-01
	powLG2    = 6.93147180559945286227e-01
	powLG2H   = 6.93147182464599609375e-01
	powLG2L   = -1.90465429995776804525e-09
	powOVT    = 8.0085662595372944372e-017
	powCP     = 9.61796693925975554329e-01
	powCPH    = 9.61796700954437255859e-01
	powCPL    = -7.02846165095275826516e-09
	powIVLN2H = 1.44269502162933349609e+00
	powIVLN2L = 1.92596299112661746887e-08
)

func highWord(x float64) uint32 { return uint32(math.Float64bits(x) >> 32) }
func withHighWord(x float64, hi uint32) float64 {
	return math.Float64frombits(math.Float64bits(x)&0xffffffff | uint64(hi)<<32)
}

//nolint:unparam // Preserve the source helper interface for word replacement.
func withLowWord(x float64, lo uint32) float64 {
	return math.Float64frombits(math.Float64bits(x)&0xffffffff00000000 | uint64(lo))
}

// Pow returns x raised to y, with libm 0.2.16 result bits.
//
//nolint:funlen,gocyclo,gosec // line-by-line port of a libm routine with deliberate word reinterpretation
func Pow(x, y float64) float64 {
	hx, lx := int32(highWord(x)), uint32(math.Float64bits(x))
	hy, ly := int32(highWord(y)), uint32(math.Float64bits(y))
	ix, iy := hx&0x7fffffff, hy&0x7fffffff
	// x**0 and 1**y are 1, including NaNs.
	if uint32(iy)|ly == 0 {
		return 1
	}
	if hx == 0x3ff00000 && lx == 0 {
		return 1
	}
	if ix > 0x7ff00000 || (ix == 0x7ff00000 && lx != 0) ||
		iy > 0x7ff00000 || (iy == 0x7ff00000 && ly != 0) {
		return x + y
	}
	// yisint: 0 noninteger, 1 odd integer, 2 even integer.
	var yisint, k, j int32
	if hx < 0 {
		if iy >= 0x43400000 {
			yisint = 2
		} else if iy >= 0x3ff00000 {
			k = (iy >> 20) - 0x3ff
			if k > 20 {
				j = int32(ly >> (52 - k))
				if j<<(52-k) == int32(ly) {
					yisint = 2 - (j & 1)
				}
			} else if ly == 0 {
				j = iy >> (20 - k)
				if j<<(20-k) == iy {
					yisint = 2 - (j & 1)
				}
			}
		}
	}
	if ly == 0 {
		if iy == 0x7ff00000 {
			if (ix-0x3ff00000)|int32(lx) == 0 {
				return 1
			}
			if ix >= 0x3ff00000 {
				if hy >= 0 {
					return y
				}
				return 0
			}
			if hy >= 0 {
				return 0
			}
			return -y
		}
		if iy == 0x3ff00000 {
			if hy >= 0 {
				return x
			}
			return 1 / x
		}
		if hy == 0x40000000 {
			return x * x
		}
		if hy == 0x3fe00000 && hx >= 0 {
			return math.Sqrt(x)
		}
	}
	ax := math.Abs(x)
	if lx == 0 && (ix == 0x7ff00000 || ix == 0 || ix == 0x3ff00000) {
		z := ax
		if hy < 0 {
			z = 1 / z
		}
		if hx < 0 {
			if (ix-0x3ff00000)|yisint == 0 {
				z = (z - z) / (z - z)
			} else if yisint == 1 {
				z = -z
			}
		}
		return z
	}
	s := 1.0
	if hx < 0 {
		if yisint == 0 {
			return (x - x) / (x - x)
		}
		if yisint == 1 {
			s = -1
		}
	}
	var t1, t2 float64
	if iy > 0x41e00000 {
		if iy > 0x43f00000 {
			if ix <= 0x3fefffff {
				if hy < 0 {
					return math.Inf(1)
				}
				return 0
			}
			if ix >= 0x3ff00000 {
				if hy > 0 {
					return math.Inf(1)
				}
				return 0
			}
		}
		if ix < 0x3fefffff {
			if hy < 0 {
				return s * math.Inf(1)
			}
			return s * 0
		}
		if ix > 0x3ff00000 {
			if hy > 0 {
				return s * math.Inf(1)
			}
			return s * 0
		}
		// |1-x| <= 2**-20: log(x) by x-x²/2+x³/3-x⁴/4.
		t := ax - 1
		w := (t * t) * (0.5 - float64(t*(0.3333333333333333333333-float64(t*0.25))))
		u := float64(powIVLN2H * t)
		v := float64(t*powIVLN2L) - float64(w*invln2)
		t1 = withLowWord(u+v, 0)
		t2 = v - (t1 - u)
	} else {
		t1, t2 = powLog(ax, ix)
	}
	// Multi-precision y*log2(x).
	y1 := withLowWord(y, 0)
	pl := float64((y-y1)*t1) + float64(y*t2)
	ph := float64(y1 * t1)
	z := pl + ph
	j = int32(highWord(z))
	i := int32(math.Float64bits(z))
	if j >= 0x40900000 {
		if (j-0x40900000)|i != 0 || pl+powOVT > z-ph {
			return s * math.Inf(1)
		}
	} else if j&0x7fffffff >= 0x4090cc00 {
		if (uint32(j)-0xc090cc00)|uint32(i) != 0 || pl <= z-ph {
			return s * 0
		}
	}
	return s * powExp(ph, pl, j)
}

// powLog computes log2(ax) as a high and low pair.
//
//nolint:gocritic,gosec // Preserve source interval branches and deliberate word reinterpretation.
func powLog(ax float64, ix int32) (float64, float64) {
	bp := [2]float64{1, 1.5}
	dph := [2]float64{0, 5.84962487220764160156e-01}
	dpl := [2]float64{0, 1.35003920212974897128e-08}
	var n int32
	if ix < 0x00100000 {
		ax *= 9007199254740992.0
		n -= 53
		ix = int32(highWord(ax))
	}
	n += (ix >> 20) - 0x3ff
	j := ix & 0x000fffff
	var k int32
	ix = j | 0x3ff00000
	if j <= 0x3988e {
		k = 0
	} else if j < 0xbb67a {
		k = 1
	} else {
		n++
		ix -= 0x00100000
	}
	ax = withHighWord(ax, uint32(ix))
	u := ax - bp[k]
	v := 1 / (ax + bp[k])
	ss := u * v
	sh := withLowWord(ss, 0)
	th := withHighWord(0, ((uint32(ix)>>1)|0x20000000)+0x00080000+(uint32(k)<<18))
	tl := ax - (th - bp[k])
	sl := v * ((u - float64(sh*th)) - float64(sh*tl))
	s2 := ss * ss
	r := float64(s2 * s2 * (powL1 + float64(s2*(powL2+float64(s2*(powL3+float64(s2*(powL4+float64(s2*(powL5+float64(s2*powL6)))))))))))
	r += float64(sl * (sh + ss))
	s2 = float64(sh * sh)
	th = withLowWord(3+s2+r, 0)
	tl = r - ((th - 3) - s2)
	u = float64(sh * th)
	v = float64(sl*th) + float64(tl*ss)
	ph := withLowWord(u+v, 0)
	pl := v - (ph - u)
	zh := float64(powCPH * ph)
	zl := float64(powCPL*ph) + float64(pl*powCP) + dpl[k]
	t := float64(n)
	t1 := withLowWord(((zh+zl)+dph[k])+t, 0)
	t2 := zl - (((t1 - t) - dph[k]) - zh)
	return t1, t2
}

// powExp computes 2**(ph+pl), scaling subnormal outputs with scalbn.
//
//nolint:gosec // Word casts deliberately reinterpret the binary64 exponent and sign.
func powExp(ph, pl float64, j int32) float64 {
	i := j & 0x7fffffff
	k := (i >> 20) - 0x3ff
	var n int32
	if i > 0x3fe00000 {
		n = j + (0x00100000 >> (k + 1))
		k = ((n & 0x7fffffff) >> 20) - 0x3ff
		t := withHighWord(0, uint32(n & ^(0x000fffff>>k)))
		n = ((n & 0x000fffff) | 0x00100000) >> (20 - k)
		if j < 0 {
			n = -n
		}
		ph -= t
	}
	t := withLowWord(pl+ph, 0)
	u := float64(t * powLG2H)
	v := float64((pl-(t-ph))*powLG2) + float64(t*powLG2L)
	z := u + v
	w := v - (z - u)
	t = z * z
	t1 := z - float64(t*(p1+float64(t*(p2+float64(t*(p3+float64(t*(p4+float64(t*p5)))))))))
	r := float64(z*t1)/(t1-2) - (w + float64(z*w))
	z = 1 - (r - z)
	j = int32(highWord(z))
	j += n << 20
	if j>>20 <= 0 {
		return scalbn(z, n)
	}
	return withHighWord(z, uint32(j))
}
