// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathEllipticModular",
    products: [
        .library(name: "RiceMathEllipticModular", targets: ["RiceMathEllipticModular"]),
        .executable(
            name: "RiceMathEllipticModularExample", targets: ["RiceMathEllipticModularExample"]),
    ],
    targets: [
        .systemLibrary(
            name: "CRiceMathEllipticModular", path: "Sources/CRiceMathEllipticModular"),
        .target(
            name: "RiceMathEllipticModular",
            dependencies: ["CRiceMathEllipticModular"]),
        .executableTarget(
            name: "RiceMathEllipticModularExample",
            dependencies: ["RiceMathEllipticModular"]),
        .testTarget(
            name: "RiceMathEllipticModularTests",
            dependencies: ["RiceMathEllipticModular"],
            path: "tests/RiceMathEllipticModularTests"),
    ],
    swiftLanguageModes: [.v6]
)
