/*
 * ====================================================
 * Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
 *
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

// Ported from libm 0.2.16 src/math/pow.rs (FreeBSD e_pow.c); float64 conversions prevent FMA.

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

// signedWord preserves all bits while keeping each numeric conversion in range.
func signedWord(word uint32) int32 {
	return int32(word&0x7fffffff) | (-int32(word>>31) << 31)
}

func unsignedWord(word int32) uint32 {
	return uint32(int64(word) & 0xffffffff)
}

func highWord(x float64) uint32 { return uint32(math.Float64bits(x) >> 32) }
func withHighWord(x float64, hi uint32) float64 {
	return math.Float64frombits(math.Float64bits(x)&0xffffffff | uint64(hi)<<32)
}

func clearLowWord(x float64) float64 {
	return math.Float64frombits(math.Float64bits(x) & 0xffffffff00000000)
}

// Pow returns x raised to y, with libm 0.2.16 result bits.
func Pow(x, y float64) float64 {
	hx, lx := signedWord(highWord(x)), uint32(math.Float64bits(x)&0xffffffff)
	hy, ly := signedWord(highWord(y)), uint32(math.Float64bits(y)&0xffffffff)
	ix, iy := hx&0x7fffffff, hy&0x7fffffff
	// x**0 and 1**y are 1, including NaNs.
	if uint32(iy)|ly == 0 {
		return 1
	}
	if hx == 0x3ff00000 && lx == 0 {
		return 1
	}
	if math.IsNaN(x) || math.IsNaN(y) {
		return x + y
	}
	yisint := powIntegerExponent(hx < 0, iy, ly)
	if value, ok := powSpecialExponent(x, y, hx, hy, ix, iy, lx, ly); ok {
		return value
	}
	ax := math.Abs(x)
	if value, ok := powSpecialBase(ax, hy, hx, ix, lx, yisint); ok {
		return value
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
		if value, ok := powLargeExponent(s, hy, ix, iy); ok {
			return value
		}
		t1, t2 = powNearOneLog(ax)
	} else {
		t1, t2 = powLog(ax, ix)
	}
	// Multi-precision y*log2(x).
	y1 := clearLowWord(y)
	pl := float64((y-y1)*t1) + float64(y*t2)
	ph := float64(y1 * t1)
	z := pl + ph
	j := signedWord(highWord(z))
	i := signedWord(uint32(math.Float64bits(z) & 0xffffffff))
	if j >= 0x40900000 {
		if (j-0x40900000)|i != 0 || pl+powOVT > z-ph {
			return s * math.Inf(1)
		}
	} else if j&0x7fffffff >= 0x4090cc00 {
		if (unsignedWord(j)-0xc090cc00)|unsignedWord(i) != 0 || pl <= z-ph {
			return s * 0
		}
	}
	return s * powExp(ph, pl, j)
}

// powLog computes log2(ax) as a high and low pair.
func powLog(ax float64, ix int32) (logHi, logLo float64) {
	bp := [2]float64{1, 1.5}
	dph := [2]float64{0, 5.84962487220764160156e-01}
	dpl := [2]float64{0, 1.35003920212974897128e-08}
	ax, ix, n, k := powLogNormalize(ax, ix)
	u := ax - bp[k]
	v := 1 / (ax + bp[k])
	ss := u * v
	sh := clearLowWord(ss)
	th := withHighWord(0, ((unsignedWord(ix)>>1)|0x20000000)+0x00080000+(unsignedWord(k)<<18))
	tl := ax - (th - bp[k])
	sl := v * ((u - float64(sh*th)) - float64(sh*tl))
	s2 := ss * ss
	r := float64(s2 * s2 * (powL1 + float64(s2*(powL2+float64(s2*(powL3+float64(s2*(powL4+float64(s2*(powL5+float64(s2*powL6)))))))))))
	r += float64(sl * (sh + ss))
	s2 = float64(sh * sh)
	th = clearLowWord(3 + s2 + r)
	tl = r - ((th - 3) - s2)
	u = float64(sh * th)
	v = float64(sl*th) + float64(tl*ss)
	ph := clearLowWord(u + v)
	pl := v - (ph - u)
	zh := float64(powCPH * ph)
	zl := float64(powCPL*ph) + float64(pl*powCP) + dpl[k]
	t := float64(n)
	t1 := clearLowWord(((zh + zl) + dph[k]) + t)
	t2 := zl - (((t1 - t) - dph[k]) - zh)
	return t1, t2
}

// powExp computes 2**(ph+pl), scaling subnormal outputs with scalbn.
func powExp(ph, pl float64, j int32) float64 {
	i := j & 0x7fffffff
	k := (i >> 20) - 0x3ff
	var n int32
	if i > 0x3fe00000 {
		n = j + (0x00100000 >> (k + 1))
		k = ((n & 0x7fffffff) >> 20) - 0x3ff
		t := withHighWord(0, unsignedWord(n & ^(0x000fffff>>k)))
		n = ((n & 0x000fffff) | 0x00100000) >> (20 - k)
		if j < 0 {
			n = -n
		}
		ph -= t
	}
	t := clearLowWord(pl + ph)
	u := float64(t * powLG2H)
	v := float64((pl-(t-ph))*powLG2) + float64(t*powLG2L)
	z := u + v
	w := v - (z - u)
	t = z * z
	t1 := z - float64(t*(p1+float64(t*(p2+float64(t*(p3+float64(t*(p4+float64(t*p5)))))))))
	r := float64(z*t1)/(t1-2) - (w + float64(z*w))
	z = 1 - (r - z)
	j = signedWord(highWord(z))
	j += n << 20
	if j>>20 <= 0 {
		return scalbn(z, n)
	}
	return withHighWord(z, unsignedWord(j))
}

// powIntegerExponent returns 0 for nonintegers, 1 for odd integers, and 2 for even integers.
func powIntegerExponent(negative bool, iy int32, ly uint32) int32 {
	var yisint, k, j int32
	if negative {
		if iy >= 0x43400000 {
			yisint = 2
		} else if iy >= 0x3ff00000 {
			k = (iy >> 20) - 0x3ff
			if k > 20 {
				j = signedWord(ly >> (52 - k))
				if j<<(52-k) == signedWord(ly) {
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
	return yisint
}

func powSpecialExponent(x, y float64, hx, hy, ix, iy int32, lx, ly uint32) (float64, bool) {
	if ly == 0 {
		if iy == 0x7ff00000 {
			if (ix-0x3ff00000)|signedWord(lx) == 0 {
				return 1, true
			}
			if ix >= 0x3ff00000 {
				if hy >= 0 {
					return y, true
				}
				return 0, true
			}
			if hy >= 0 {
				return 0, true
			}
			return -y, true
		}
		if iy == 0x3ff00000 {
			if hy >= 0 {
				return x, true
			}
			return 1 / x, true
		}
		if hy == 0x40000000 {
			return x * x, true
		}
		if hy == 0x3fe00000 && hx >= 0 {
			return math.Sqrt(x), true
		}
	}
	return 0, false
}

func powSpecialBase(ax float64, hy, hx, ix int32, lx uint32, yisint int32) (float64, bool) {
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
		return z, true
	}
	return 0, false
}

func powLargeExponent(s float64, hy, ix, iy int32) (float64, bool) {
	if iy > 0x43f00000 {
		if ix <= 0x3fefffff {
			if hy < 0 {
				return math.Inf(1), true
			}
			return 0, true
		}
		if ix >= 0x3ff00000 {
			if hy > 0 {
				return math.Inf(1), true
			}
			return 0, true
		}
	}
	if ix < 0x3fefffff {
		if hy < 0 {
			return s * math.Inf(1), true
		}
		return s * 0, true
	}
	if ix > 0x3ff00000 {
		if hy > 0 {
			return s * math.Inf(1), true
		}
		return s * 0, true
	}
	return 0, false
}

// powLogNormalize selects the logarithm interval and removes the binary exponent.
func powLogNormalize(ax float64, ix int32) (outAx float64, outIx, outN, outK int32) {
	var n int32
	if ix < 0x00100000 {
		ax *= 9007199254740992.0
		n -= 53
		ix = signedWord(highWord(ax))
	}
	n += (ix >> 20) - 0x3ff
	j := ix & 0x000fffff
	var k int32
	ix = j | 0x3ff00000
	switch {
	case j <= 0x3988e:
		k = 0
	case j < 0xbb67a:
		k = 1
	default:
		n++
		ix -= 0x00100000
	}
	ax = withHighWord(ax, unsignedWord(ix))
	return ax, ix, n, k
}

func powNearOneLog(ax float64) (logHi, logLo float64) {
	// |1-x| <= 2**-20: log(x) by x-x²/2+x³/3-x⁴/4.
	t := ax - 1
	w := (t * t) * (0.5 - float64(t*(0.3333333333333333333333-float64(t*0.25))))
	u := float64(powIVLN2H * t)
	v := float64(t*powIVLN2L) - float64(w*invln2)
	t1 := clearLowWord(u + v)
	t2 := v - (t1 - u)
	return t1, t2
}
