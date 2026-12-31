# libasoboy

C library for `asoboy`.

## Build

Invoke `cargo build --release -plibasoboy` from anywhere within the repository
to build this library.

This produces both a static and a dynamic library under `target/release`.

## Usage

To use this library, include [`asoboy.h`](./include/asoboy.h) and link against
either of the compiled libraries. Every function is documented in the header.

> [!IMPORTANT]
>
> The header requires C23.

## License

For information regarding licensure, please see the project's
[README](/README.md#license).
