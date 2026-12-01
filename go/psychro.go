// Package psychro provides moist-air properties, porting this repository's Rust
// crate. SI uses degC, Pa, kg, m and J; IP uses degF, psi, lb, ft and Btu.
package psychro

// Version is the version shared with the Rust crate.
const Version = "0.1.0"

// MoistAir holds a moist-air state in the selected unit system.
type MoistAir struct {
	HumRatio           float64 // kg/kg (SI), lb/lb (IP).
	TWetBulb           float64 // degC (SI), degF (IP).
	TDewPoint          float64 // degC (SI), degF (IP).
	RelHum             float64 // Fraction from zero to one.
	VapPres            float64 // Pa (SI), psi (IP).
	MoistAirEnthalpy   float64 // J/kg (SI), Btu/lb (IP).
	MoistAirVolume     float64 // m³/kg (SI), ft³/lb (IP).
	DegreeOfSaturation float64 // Humidity ratio divided by saturation humidity ratio.
}

// MoistAir32 holds a state with the same fields and units as MoistAir.
type MoistAir32 struct {
	HumRatio           float32
	TWetBulb           float32
	TDewPoint          float32
	RelHum             float32
	VapPres            float32
	MoistAirEnthalpy   float32
	MoistAirVolume     float32
	DegreeOfSaturation float32
}

// To32 rounds each field once to single precision.
func (m MoistAir) To32() MoistAir32 {
	return MoistAir32{
		HumRatio: float32(m.HumRatio), TWetBulb: float32(m.TWetBulb),
		TDewPoint: float32(m.TDewPoint), RelHum: float32(m.RelHum),
		VapPres: float32(m.VapPres), MoistAirEnthalpy: float32(m.MoistAirEnthalpy),
		MoistAirVolume: float32(m.MoistAirVolume), DegreeOfSaturation: float32(m.DegreeOfSaturation),
	}
}
