# AsoboyKit

Swift package for `asoboy`.

## Build

Use the included [`Makefile`](./Makefile) to compile the [C library][lib] and
bundle it for the [package](./pkg):

[lib]: ../capi

```
make
```

> [!IMPORTANT]
>
> In order to compile [`asoboy-ios`](../../apps/ios), you must first compile
> this library. This may eventually become automated within Xcode as a build
> step in the future.

## Usage

To use this package, add [`pkg`](./pkg) as a local dependency, then import
`AsoboyKit`.

> [!IMPORTANT]
>
> The C header requires C23, so any target that imports `AsoboyKit` must pass
> `-Xcc -std=c23` to the Swift compiler.

## License

For information regarding licensure, please see the project's
[README](/README.md#license).
