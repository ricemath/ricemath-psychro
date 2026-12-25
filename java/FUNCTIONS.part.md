### `calcFromRelHum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Methods:** `calcFromRelHumIp` and `calcFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `calcFromTDewPoint`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Methods:** `calcFromTDewPointIp` and `calcFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `calcFromTWetBulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Methods:** `calcFromTWetBulbIp` and `calcFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `degreeOfSaturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Methods:** `degreeOfSaturationIp` and `degreeOfSaturationSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `dryAirDensity`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Methods:** `dryAirDensityIp` and `dryAirDensitySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Density of dry air, in kg/m3 (SI form) or lb/ft3 (IP form).

### `dryAirEnthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Methods:** `dryAirEnthalpyIp` and `dryAirEnthalpySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Enthalpy of dry air, in J/kg (SI form) or Btu/lb (IP form).

### `dryAirVolume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Methods:** `dryAirVolumeIp` and `dryAirVolumeSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Specific volume of dry air, in m3/kg (SI form) or ft3/lb (IP form).

### `humRatioFromEnthalpyAndTDryBulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Methods:** `humRatioFromEnthalpyAndTDryBulbIp` and `humRatioFromEnthalpyAndTDryBulbSi`. Each has a float form with the same name.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromRelHum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Methods:** `humRatioFromRelHumIp` and `humRatioFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromSpecificHum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Methods:** `humRatioFromSpecificHumIp` and `humRatioFromSpecificHumSi`. Each has a float form with the same name.

**Inputs:**

- `specificHum`: Specific humidity, mass of water per mass of moist air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromTDewPoint`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Methods:** `humRatioFromTDewPointIp` and `humRatioFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromTWetBulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Methods:** `humRatioFromTWetBulbIp` and `humRatioFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromVapPres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Methods:** `humRatioFromVapPresIp` and `humRatioFromVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `moistAirDensity`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Methods:** `moistAirDensityIp` and `moistAirDensitySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Density of moist air (mass of dry air plus water per volume), in kg/m3 (SI form) or lb/ft3 (IP form).

### `moistAirEnthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Methods:** `moistAirEnthalpyIp` and `moistAirEnthalpySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).

### `moistAirVolume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Methods:** `moistAirVolumeIp` and `moistAirVolumeSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).

### `relHumFromHumRatio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Methods:** `relHumFromHumRatioIp` and `relHumFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `relHumFromTDewPoint`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Methods:** `relHumFromTDewPointIp` and `relHumFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `relHumFromTWetBulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Methods:** `relHumFromTWetBulbIp` and `relHumFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `relHumFromVapPres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Methods:** `relHumFromVapPresIp` and `relHumFromVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `satAirEnthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Methods:** `satAirEnthalpyIp` and `satAirEnthalpySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Enthalpy of saturated air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).

### `satHumRatio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Methods:** `satHumRatioIp` and `satHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio of saturated air, in kg/kg (SI form) or lb/lb (IP form).

### `satVapPres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Methods:** `satVapPresIp` and `satVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Saturation vapour pressure, in Pa (SI form) or psi (IP form).

### `seaLevelPressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Methods:** `seaLevelPressureIp` and `seaLevelPressureSi`. Each has a float form with the same name.

**Inputs:**

- `stationPressure`: Observed pressure at the station altitude, in Pa (SI form) or psi (IP form).
- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).
- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Pressure reduced to sea level, in Pa (SI form) or psi (IP form).

### `specificHumFromHumRatio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Methods:** `specificHumFromHumRatioIp` and `specificHumFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Specific humidity, mass of water per mass of moist air, in kg/kg (SI form) or lb/lb (IP form).

### `standardAtmPressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Methods:** `standardAtmPressureIp` and `standardAtmPressureSi`. Each has a float form with the same name.

**Inputs:**

- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).

**Result:**

- Pressure of the standard atmosphere at the altitude, in Pa (SI form) or psi (IP form).

### `standardAtmTemperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Methods:** `standardAtmTemperatureIp` and `standardAtmTemperatureSi`. Each has a float form with the same name.

**Inputs:**

- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).

**Result:**

- Temperature of the standard atmosphere at the altitude, in degC (SI form) or degF (IP form).

### `stationPressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Methods:** `stationPressureIp` and `stationPressureSi`. Each has a float form with the same name.

**Inputs:**

- `seaLevelPressure`: Pressure reduced to sea level, in Pa (SI form) or psi (IP form).
- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).
- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Observed pressure at the station altitude, in Pa (SI form) or psi (IP form).

### `tCelsiusFromTKelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Methods:** `tCelsiusFromTKelvinSi`. Each has a float form with the same name.

**Inputs:**

- `tKelvin`: Temperature in kelvin, in K.

**Result:**

- Temperature in degrees Celsius, in degC.

### `tDewPointFromHumRatio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Methods:** `tDewPointFromHumRatioIp` and `tDewPointFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDewPointFromRelHum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Methods:** `tDewPointFromRelHumIp` and `tDewPointFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDewPointFromTWetBulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Methods:** `tDewPointFromTWetBulbIp` and `tDewPointFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDewPointFromVapPres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Methods:** `tDewPointFromVapPresIp` and `tDewPointFromVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDryBulbFromEnthalpyAndHumRatio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Methods:** `tDryBulbFromEnthalpyAndHumRatioIp` and `tDryBulbFromEnthalpyAndHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Dry-bulb temperature, in degC (SI form) or degF (IP form).

### `tDryBulbFromMoistAirVolumeAndHumRatio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Methods:** `tDryBulbFromMoistAirVolumeAndHumRatioIp` and `tDryBulbFromMoistAirVolumeAndHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `volume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Dry-bulb temperature, in degC (SI form) or degF (IP form).

### `tFahrenheitFromTRankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Methods:** `tFahrenheitFromTRankineIp`. Each has a float form with the same name.

**Inputs:**

- `tRankine`: Temperature in degrees Rankine, in degR.

**Result:**

- Temperature in degrees Fahrenheit, in degF.

### `tKelvinFromTCelsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Methods:** `tKelvinFromTCelsiusSi`. Each has a float form with the same name.

**Inputs:**

- `tCelsius`: Temperature in degrees Celsius, in degC.

**Result:**

- Temperature in kelvin, in K.

### `tRankineFromTFahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Methods:** `tRankineFromTFahrenheitIp`. Each has a float form with the same name.

**Inputs:**

- `tFahrenheit`: Temperature in degrees Fahrenheit, in degF.

**Result:**

- Temperature in degrees Rankine, in degR.

### `tWetBulbFromHumRatio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Methods:** `tWetBulbFromHumRatioIp` and `tWetBulbFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Wet-bulb temperature, in degC (SI form) or degF (IP form).

### `tWetBulbFromRelHum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Methods:** `tWetBulbFromRelHumIp` and `tWetBulbFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Wet-bulb temperature, in degC (SI form) or degF (IP form).

### `tWetBulbFromTDewPoint`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Methods:** `tWetBulbFromTDewPointIp` and `tWetBulbFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Wet-bulb temperature, in degC (SI form) or degF (IP form).

### `vapPresFromHumRatio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Methods:** `vapPresFromHumRatioIp` and `vapPresFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

### `vapPresFromRelHum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Methods:** `vapPresFromRelHumIp` and `vapPresFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).

**Result:**

- Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

### `vapPresFromTDewPoint`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Methods:** `vapPresFromTDewPointIp` and `vapPresFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).

**Result:**

- Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

### `vaporPressureDeficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Methods:** `vaporPressureDeficitIp` and `vaporPressureDeficitSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Vapour pressure deficit, in Pa (SI form) or psi (IP form).

