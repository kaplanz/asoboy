# libretro

> **[RetroArch]** is a free and open-source, cross-platform frontend for
> emulators, game engines, video games, media players and other applications. It
> is the reference implementation of the **[libretro]** API, designed to be fast,
> lightweight, portable and without dependencies.

[retroarch]: https://www.retroarch.com
[libretro]:  https://www.libretro.com

## Build

Use the included [`Makefile`](./Makefile) to compile the [C library][lib] and
link it into the core:

[lib]: ../../bind/capi

```
make
```

This produces a single, self-contained dynamic library under `build`.

> [!IMPORTANT]
>
> Building requires a C23 compiler, on either macOS or Linux.

## Usage

To use this port, add the compiled dynamic library (usually called
`asoboy_libretro.so`) to your local **RetroArch** installation. For more
information, consult **libretro**'s [documentation][docs].

To list the core's name and system in the menus, also add
[`asoboy_libretro.info`](./asoboy_libretro.info) to the core info directory.

[docs]: https://docs.libretro.com

> [!TIP]
>
> On macOS, dynamic libraries use the `.dylib` extension.

## Progress

- [x] Emulator
  - [x] Audio
  - [x] Cartridge
    - [x] Save RAM to disk
  - [x] Joypad
    - [x] Controller support
  - [x] Video
    - [ ] Custom palettes
- [ ] Features
  - [ ] Network play
  - [ ] Save states

## License

For information regarding licensure, please see the project's
[README](/README.md#license).
