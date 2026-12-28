// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathQinfo",
    products: [
        .library(name: "RiceMathQinfo", targets: ["RiceMathQinfo"]),
        .executable(name: "RiceMathQinfoExample", targets: ["RiceMathQinfoExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathQinfo", path: "Sources/CRiceMathQinfo"),
        .target(name: "RiceMathQinfo", dependencies: ["CRiceMathQinfo"]),
        .executableTarget(name: "RiceMathQinfoExample", dependencies: ["RiceMathQinfo"]),
        .testTarget(
            name: "RiceMathQinfoTests",
            dependencies: ["RiceMathQinfo"],
            path: "tests/RiceMathQinfoTests"
        ),
    ]
)
