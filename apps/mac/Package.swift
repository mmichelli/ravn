// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Ravn",
    platforms: [.macOS(.v14)],
    targets: [.executableTarget(name: "Ravn", path: "Sources/Ravn")]
)
