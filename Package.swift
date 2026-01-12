// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "wallscaler",
    platforms: [
        .macOS(.v13)
    ],
    products: [
        .executable(
            name: "wallscaler",
            targets: ["wallscaler"]
        )
    ],
    dependencies: [
        .package(url: "https://github.com/apple/swift-argument-parser", from: "1.3.0")
    ],
    targets: [
        .executableTarget(
            name: "wallscaler",
            dependencies: [
                .product(name: "ArgumentParser", package: "swift-argument-parser")
            ],
            path: "Sources"
        )
    ]
)
