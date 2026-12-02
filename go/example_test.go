package psychro_test

import (
	"errors"
	"fmt"

	psychro "github.com/ricemath/ricemath-psychro-rust/go"
)

func ExampleSystem_TDewPointFromRelHum() {
	dew, err := psychro.SI.TDewPointFromRelHum(25, 0.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dew point %.10g degC\n", dew)
	// Output:
	// dew point 13.86397327 degC
}

func ExampleSystem_CalcFromRelHum() {
	// docs:start
	air, err := psychro.SI.CalcFromRelHum(25, 0.5, 101325)
	if err != nil {
		panic(err)
	}
	fmt.Printf("humidity ratio %.10g kg/kg, wet bulb %.10g degC, dew point %.10g degC\n", air.HumRatio, air.TWetBulb, air.TDewPoint)
	fmt.Printf("enthalpy %.10g J/kg, volume %.10g m3/kg\n", air.MoistAirEnthalpy, air.MoistAirVolume)
	// docs:end

	// Output:
	// humidity ratio 0.009881043691 kg/kg, wet bulb 17.88934225 degC, dew point 13.86397327 degC
	// enthalpy 50321.9588 J/kg, volume 0.8580432639 m3/kg
}

func ExampleSystem32_SatVapPres() {
	pressure, err := psychro.SI32.SatVapPres(25)
	if err != nil {
		panic(err)
	}
	fmt.Printf("saturation pressure %.10g Pa\n", pressure)
	// Output:
	// saturation pressure 3169.216553 Pa
}

func Example_errors() {
	// docs:start
	_, err := psychro.SI.TDewPointFromRelHum(25, 1.5)
	fmt.Printf("out of range: %t\n", errors.Is(err, psychro.ErrOutOfRange))
	var detail *psychro.Error
	if errors.As(err, &detail) {
		fmt.Printf("kind %s, input %s\n", detail.Kind, detail.Input)
	}
	// docs:end

	// Output:
	// out of range: true
	// kind out_of_range, input rel_hum
}
