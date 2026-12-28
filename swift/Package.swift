// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathPsychro",
    products: [
        .library(name: "RiceMathPsychro", targets: ["RiceMathPsychro"]),
        .executable(name: "RiceMathPsychroExample", targets: ["RiceMathPsychroExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathPsychro", path: "Sources/CRiceMathPsychro"),
        .target(name: "RiceMathPsychro", dependencies: ["CRiceMathPsychro"]),
        .executableTarget(name: "RiceMathPsychroExample", dependencies: ["RiceMathPsychro"]),
        .testTarget(
            name: "RiceMathPsychroTests",
            dependencies: ["RiceMathPsychro"],
            path: "tests/RiceMathPsychroTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
