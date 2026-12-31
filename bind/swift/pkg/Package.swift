// swift-tools-version: 6.2
//
// The swift-tools-version declares the minimum version of Swift required to
// build this package.

import PackageDescription

let package = Package(
    name: "asoboy",
    platforms: [
        .iOS(.v26),
        .macOS(.v26),
    ],
    products: [
        // Products define the executables and libraries a package produces,
        // making them visible to other packages.
        .library(
            name: "AsoboyKit",
            targets: ["AsoboyKit"],
        ),
    ],
    targets: [
        // Targets are the basic building blocks of a package, defining a module
        // or a test suite.
        //
        // Targets can depend on other targets in this package and products from
        // dependencies.
        .target(
            name: "AsoboyKit",
            dependencies: [
                .target(name: "AsoboyFFI"),
            ],
            swiftSettings: [
                // The C header requires C23.
                .unsafeFlags(["-Xcc", "-std=c23"]),
            ],
        ),
        .binaryTarget(
            name: "AsoboyFFI",
            // Swift packages importing this locally will not be able to import
            // the C library unless you use a relative path.
            path: "./AsoboyFFI.xcframework"
        ),
    ]
)
