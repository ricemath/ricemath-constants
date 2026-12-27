// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathConstants",
    products: [
        .library(name: "RiceMathConstants", targets: ["RiceMathConstants"]),
        .executable(name: "RiceMathConstantsExample", targets: ["RiceMathConstantsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathConstants"),
        .target(name: "RiceMathConstants", dependencies: ["CRiceMathConstants"]),
        .executableTarget(name: "RiceMathConstantsExample", dependencies: ["RiceMathConstants"]),
        .testTarget(
            name: "RiceMathConstantsTests",
            dependencies: ["RiceMathConstants"],
            path: "tests/RiceMathConstantsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
