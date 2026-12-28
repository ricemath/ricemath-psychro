// DO NOT EDIT. Written by tools/gen_swift.py from swift/README.md.
import Foundation
import RiceMathPsychro

do {
    let kelvin = try tKelvinFromTCelsiusSi(tCelsius: 25.0)
    print(String(format: "%.2f K", kelvin))
    let air = try calcFromRelHumSi(tDryBulb: 25.0, relHum: 0.5, pressure: 101_325.0)
    print(String(format: "%.2f degC wet bulb", air.tWetBulb))
} catch {
    print("error: \(error)")
}
