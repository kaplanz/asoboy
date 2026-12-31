// File:        asoboy.h
// Author:      Zakhary Kaplan <https://zakhary.dev>
// Created:     31 Dec 2026
// SPDX-License-Identifier: MIT OR Apache-2.0

/**
 * @file  asoboy.h
 * @brief Asoboy: Cycle-accurate Game Boy emulator.
 *
 * This library provides cycle-accurate emulation of the original Game Boy
 * (DMG).
 *
 * The emulation loop is driven by the caller, with each cycle emulated
 * synchronously. The caller is also responsible for frame pacing, input
 * polling, and video and audio output. ROMs and saved games are exchanged
 * through memory buffers, and no file I/O is performed.
 *
 * Functions are thread-safe with respect to distinct instances. Concurrent
 * access to the same instance requires external synchronization.
 */

#ifndef ASOBOY_H
#define ASOBOY_H

#if !defined(__STDC_VERSION__) || __STDC_VERSION__ < 202311L
#    error "asoboy.h requires C23 or later"
#endif

#include <stddef.h>
#include <stdint.h>

/*----------------------------------------------------------------------------*
 * Version                                                                    *
 *----------------------------------------------------------------------------*/

/// Gets the library version.
///
/// Returns the compile-time version string from the linked library.
const char *asoboy_version(void);

/*----------------------------------------------------------------------------*
 * Errors                                                                     *
 *----------------------------------------------------------------------------*/

/*
 * Functions that can fail return an `asoboy_result_t`: success is indicated by
 * `ASOBOY_OK`, and failure by a negative value (usually `ASOBOY_ERR`). After a
 * failure, details of the error are available from `asoboy_error_last()`.
 *
 * The library stores the last error of each thread, until another function
 * fails on the same thread. To keep an error for longer, copy its description.
 *
 * An internal error is always caused by a bug in the library. After one occurs,
 * the instance in use must be destroyed and not used again.
 */

/// Return codes.
///
/// Failures are always negative. After a failure, call `asoboy_error_last()` to
/// get the error.
typedef enum asoboy_result {
    /// Success.
    ASOBOY_OK  =  0,
    /// Failure.
    ASOBOY_ERR = -1,
} asoboy_result_t;

/// Library error.
///
/// Contains the reason that a function failed. Use `asoboy_error_source()` to
/// get the underlying cause, and `asoboy_strerror()` to get a description.
typedef struct asoboy_error asoboy_error_t;

/// Gets the last error on the calling thread.
///
/// The error is invalidated when another function fails on the same thread, or
/// when the thread exits. Any causes and descriptions obtained from it are
/// invalidated at the same time.
///
/// Not cleared on success. To determine whether a function failed, check its
/// result instead.
///
/// @return  Last error, or `NULL` if no function has failed on this thread.
[[nodiscard]]
const asoboy_error_t *asoboy_error_last(void);

/// Gets the underlying cause of an error.
///
/// @param err  Library error.
/// @return     Cause of the error, or `NULL` if there is none. Valid until
///             `err` is invalidated.
[[nodiscard]]
const asoboy_error_t *asoboy_error_source(const asoboy_error_t *err);

/// Gets a description of an error.
///
/// Does not include the underlying cause, which is available from
/// `asoboy_error_source()`.
///
/// @param err  Library error.
/// @return     Description of the error. Valid until `err` is invalidated.
[[nodiscard]]
const char *asoboy_strerror(const asoboy_error_t *err);

/*----------------------------------------------------------------------------*
 * Logging                                                                    *
 *----------------------------------------------------------------------------*/

/// Logging levels.
typedef enum asoboy_log_level {
    /// Disables logging.
    ///
    /// A level lower than all log levels.
    ASOBOY_LOG_OFF   = 0,
    /// Errors.
    ///
    /// Designates very serious errors.
    ASOBOY_LOG_ERROR = 1,
    /// Warnings.
    ///
    /// Designates hazardous situations.
    ASOBOY_LOG_WARN  = 2,
    /// Information.
    ///
    /// Designates useful information.
    ASOBOY_LOG_INFO  = 3,
    /// Diagnostics.
    ///
    /// Designates lower priority information.
    ASOBOY_LOG_DEBUG = 4,
    /// Verbose diagnostics.
    ///
    /// Designates very low priority, often extremely verbose, information.
    ASOBOY_LOG_TRACE = 5,
} asoboy_log_level_t;

/// Logging callback.
///
/// Invoked on the thread that logged the message, and possibly on multiple
/// threads concurrently. Must not call any library functions.
///
/// The library owns `scope` and `msg`, which are only valid until the callback
/// returns.
///
/// @param ctx    Opaque data provided to `asoboy_log_init()`.
/// @param level  Logging level of the message.
/// @param scope  Path of the library component that logged the message. Allows
///               the callback to ignore messages from certain components.
/// @param msg    Formatted text of the log message.
typedef void (*asoboy_logger_t)(
    void *ctx, asoboy_log_level_t level, const char *scope, const char *msg
);

/// Initializes logging.
///
/// Applies to the entire process, and may only be called once. Both the logger
/// and `ctx` must remain valid until the process exits.
///
/// Nothing is logged until a level is set with `asoboy_log_set_level()`.
///
/// @param logger  Callback to invoke for each message.
/// @param ctx     Opaque data passed to the logger. May be `NULL`.
///
/// @par Errors
///
/// Returns an error if `logger` is `NULL`, or if logging is already
/// initialized.
[[nodiscard]]
asoboy_result_t asoboy_log_init(asoboy_logger_t logger, void *ctx);

/// Sets the global maximum log level.
///
/// Applies to the entire process, and may be called at any time. Messages above
/// this level are discarded. The default is `ASOBOY_LOG_OFF`.
///
/// @param level  Maximum level to log. Values out of range are clamped.
void asoboy_log_set_level(asoboy_log_level_t level);

/*----------------------------------------------------------------------------*
 * Cartridge                                                                  *
 *----------------------------------------------------------------------------*/

/// Game cartridge.
///
/// Contains the ROM and external RAM, along with any mapper hardware. Use
/// `asoboy_insert()` to insert the cartridge into an emulator.
typedef struct asoboy_cart asoboy_cart_t;

/// Constructs a new cartridge.
///
/// Parses the header from the ROM, then initializes the appropriate memory bank
/// controller.
///
/// Cartridge integrity is not checked, as games with bad checksums can still be
/// played. To check that the checksums in the header match the ROM, use
/// `asoboy_cart_new_checked()`.
///
/// @param rom       ROM data. Copied, and may be freed after the call.
/// @param len       Length of `rom` in bytes.
/// @param[out] out  New cartridge.
///
/// @par Errors
///
/// Returns an error when the cartridge could not be constructed. This will
/// either be due to invalid header bytes or an unsupported cartridge type. Also
/// returns an error if `rom` or `out` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_cart_new(
    const uint8_t *rom, size_t len, asoboy_cart_t **out
);

/// Constructs a new cartridge, checking for cartridge integrity.
///
/// Parses the header from the ROM, then initializes the appropriate memory bank
/// controller. The checksums in the header must match the ROM.
///
/// @param rom       ROM data. Copied, and may be freed after the call.
/// @param len       Length of `rom` in bytes.
/// @param[out] out  New cartridge.
///
/// @par Errors
///
/// Returns an error when the cartridge could not be constructed. This will be
/// due to invalid header bytes, a bad checksum, or an unsupported cartridge
/// type. Also returns an error if `rom` or `out` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_cart_new_checked(
    const uint8_t *rom, size_t len, asoboy_cart_t **out
);

/// Destroys a cartridge instance.
///
/// An inserted cartridge is owned by the emulator, and is destroyed along with
/// it. To destroy it separately, first eject it using `asoboy_eject()`.
///
/// @param cart  Cartridge instance. If `NULL`, this is a no-op.
void asoboy_cart_free(asoboy_cart_t *cart);

/// Checks if a cartridge can be constructed from a ROM.
///
/// Cartridge integrity is not checked, as games with bad checksums can still be
/// played. To check that the checksums in the header match the ROM, use
/// `asoboy_cart_new_checked()`.
///
/// @param rom  ROM data.
/// @param len  Length of `rom` in bytes.
///
/// @par Errors
///
/// Returns an error if the ROM contained invalid header bytes, or if the
/// cartridge type is unsupported. Also returns an error if `rom` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_cart_check(const uint8_t *rom, size_t len);

/// Calculates the header checksum.
///
/// An 8-bit checksum computed from the cartridge header bytes.
///
/// @param rom       ROM data.
/// @param len       Length of `rom` in bytes.
/// @param[out] out  Calculated checksum.
///
/// @par Errors
///
/// Returns an error if `rom` or `out` is `NULL`, or if the ROM is missing
/// header bytes.
[[nodiscard]]
asoboy_result_t asoboy_cart_hchk(const uint8_t *rom, size_t len, uint8_t *out);

/// Calculates the global checksum.
///
/// A 16-bit checksum computed from the entire cartridge ROM (excluding the two
/// bytes of the checksum itself). This checksum is not usually verified.
///
/// @param rom       ROM data.
/// @param len       Length of `rom` in bytes.
/// @param[out] out  Calculated checksum.
///
/// @par Errors
///
/// Returns an error if `rom` or `out` is `NULL`, or if the ROM is missing
/// header bytes.
[[nodiscard]]
asoboy_result_t asoboy_cart_gchk(const uint8_t *rom, size_t len, uint16_t *out);

/// Mapper hardware.
///
/// What kind of hardware is present on the cartridge. Used to access ROM and
/// RAM beyond what can be addressed directly, and may provide additional
/// features, such as a real-time clock, a rumble motor, or an infrared port.
///
/// Not all mappers are currently supported.
typedef enum asoboy_cart_mapper {
    /// No mapper.
    ASOBOY_CART_MAPPER_NONE,
    /// Memory bank controller 1 (MBC1).
    ASOBOY_CART_MAPPER_MBC1,
    /// Memory bank controller 2 (MBC2), with built-in RAM.
    ASOBOY_CART_MAPPER_MBC2,
    /// Memory bank controller 3 (MBC3).
    ASOBOY_CART_MAPPER_MBC3,
    /// Memory bank controller 5 (MBC5).
    ASOBOY_CART_MAPPER_MBC5,
    /// Memory bank controller 6 (MBC6), with flash memory.
    ASOBOY_CART_MAPPER_MBC6,
    /// Memory bank controller 7 (MBC7), with an accelerometer.
    ASOBOY_CART_MAPPER_MBC7,
    /// MMM01, for collections of several games.
    ASOBOY_CART_MAPPER_MMM01,
    /// M161, for collections of several games.
    ASOBOY_CART_MAPPER_M161,
    /// Hudson HuC1, with an infrared port.
    ASOBOY_CART_MAPPER_HUC1,
    /// Hudson HuC3, with an infrared port and a real-time clock.
    ASOBOY_CART_MAPPER_HUC3,
    /// Game Boy Camera.
    ASOBOY_CART_MAPPER_CAMERA,
} asoboy_cart_mapper_t;

/// Destination code.
///
/// Whether this version of the game is intended to be sold in Japan or
/// elsewhere.
typedef enum asoboy_cart_region {
    /// Worldwide release.
    ASOBOY_CART_REGION_WORLD,
    /// Japanese exclusive.
    ASOBOY_CART_REGION_JAPAN,
} asoboy_cart_region_t;

/// Cartridge header.
///
/// Information about the ROM and the cartridge containing it.
typedef struct asoboy_cart_header {
    /// Game information.
    struct {
        /// Title.
        ///
        /// The title of the game in uppercase ASCII. Empty if missing from the
        /// header.
        char title[17];
        /// Destination code.
        asoboy_cart_region_t region;
        /// Mask ROM version number.
        ///
        /// Version number of the game.
        uint8_t version;
    } about;
    /// Data integrity.
    struct {
        /// Nintendo logo.
        ///
        /// Whether the cartridge was officially licensed by Nintendo.
        /// Cartridges must include the expected bytes to render Nintendo's logo
        /// in the boot ROM.
        bool logo;
        /// Header checksum.
        ///
        /// An 8-bit checksum computed from the cartridge header bytes.
        uint8_t hchk;
        /// Global checksum.
        ///
        /// A 16-bit checksum computed from the entire cartridge ROM (excluding
        /// these two bytes). This checksum is not usually verified.
        uint16_t gchk;
    } check;
    /// Mapper hardware.
    asoboy_cart_mapper_t mapper;
    /// Additional hardware.
    struct {
        /// Whether the cartridge has external RAM.
        bool exram;
        /// Whether the cartridge has a battery, used to keep saved games.
        bool power;
        /// Whether the cartridge has a real-time clock.
        bool clock;
        /// Whether the cartridge has a rumble motor.
        bool motor;
    } extras;
    /// Memory hardware.
    struct {
        /// ROM size.
        ///
        /// How much ROM is present on the cartridge, in bytes.
        uint32_t romsz;
        /// RAM size.
        ///
        /// How much RAM is present on the cartridge, if any, in bytes.
        uint32_t ramsz;
    } memory;
    /// Model compatibility.
    struct {
        /// DMG flag.
        ///
        /// Whether this cartridge is compatible with the DMG model.
        bool dmg;
        /// CGB flag.
        ///
        /// Whether this cartridge is compatible with the CGB model.
        bool cgb;
        /// SGB flag.
        ///
        /// Whether this cartridge is compatible with the SGB model.
        bool sgb;
    } compat;
} asoboy_cart_header_t;

/// Gets the cartridge's parsed header.
///
/// @param cart      Cartridge instance.
/// @param[out] out  Cartridge header.
///
/// @par Errors
///
/// Returns an error if `cart` or `out` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_cart_header(
    const asoboy_cart_t *cart, asoboy_cart_header_t *out
);

/// Flashes data onto the cartridge's RAM.
///
/// Data beyond the size of the RAM is ignored. If `len` is less than the size
/// of the RAM, the remainder is left unchanged.
///
/// @param cart  Cartridge instance.
/// @param data  Saved data.
/// @param len   Length of `data` in bytes.
///
/// @par Errors
///
/// Returns an error if `cart` or `data` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_cart_flash(
    asoboy_cart_t *cart, const uint8_t *data, size_t len
);

/// Dumps contents of the cartridge's RAM.
///
/// The required buffer size can be queried by passing `NULL` for `buf`. It may
/// differ from the RAM size in the header, which does not include RAM that is
/// built into the mapper.
///
/// @param cart         Cartridge instance.
/// @param buf          Buffer to write, or `NULL`.
/// @param[in,out] len  Size of `buf` in bytes. Set to the size of the RAM on
///                     success.
///
/// @par Errors
///
/// Returns an error if `cart` or `len` is `NULL`, or if `buf` is too small.
[[nodiscard]]
asoboy_result_t asoboy_cart_dump(
    const asoboy_cart_t *cart, uint8_t *buf, size_t *len
);

/*----------------------------------------------------------------------------*
 * Emulator                                                                   *
 *----------------------------------------------------------------------------*/

/// Clock frequency.
///
/// Crystal oscillator frequency of 4 MiHz, in Hz.
constexpr uint32_t ASOBOY_CLOCK = 4194304;

/// Emulator instance.
///
/// Use `asoboy_insert()` to insert a cartridge, and `asoboy_cycle()` to emulate
/// a single cycle.
typedef struct asoboy asoboy_t;

/// Constructs a new emulator.
///
/// If no boot ROM is provided, the bootup sequence is simulated. This prepares
/// the emulator to run the contents of a game cartridge.
///
/// New instances behave deterministically, starting from the same state as
/// after a hard reset. Use `asoboy_reset()` for a soft reset.
///
/// @param boot      Boot ROM data, or `NULL`. Copied, and may be freed after
///                  the call.
/// @param len       Length of `boot` in bytes. Ignored if `boot` is `NULL`.
/// @param[out] out  New emulator.
///
/// @par Errors
///
/// Returns an error if `out` is `NULL`, or if the boot ROM is not 256 bytes
/// long.
[[nodiscard]]
asoboy_result_t asoboy_new(const uint8_t *boot, size_t len, asoboy_t **out);

/// Destroys an emulator instance.
///
/// The inserted cartridge, if any, is destroyed along with it. To keep the
/// cartridge, first eject it using `asoboy_eject()`.
///
/// @param emu  Emulator instance. If `NULL`, this is a no-op.
void asoboy_free(asoboy_t *emu);

/// Performs a soft reset.
///
/// Analogous to a reset on real hardware without toggling power. Only some
/// hardware registers are reset, and memory is typically left in its previous
/// state, which can affect games that depend on it. Any pressed buttons are
/// released.
///
/// To perform a hard reset, construct a new emulator using `asoboy_new()`.
///
/// @param emu  Emulator instance.
///
/// @par Errors
///
/// Returns an error if `emu` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_reset(asoboy_t *emu);

/// Gets the inserted game cartridge, if any.
///
/// The cartridge stays inserted, and shares its memory with the one returned.
/// Concurrent access to the returned cartridge and the emulator requires
/// external synchronization.
///
/// Transfers ownership of the returned cartridge to the caller, which must
/// destroy it using `asoboy_cart_free()`. This does not affect the inserted
/// cartridge.
///
/// @param emu       Emulator instance.
/// @param[out] out  Inserted cartridge, or `NULL` if there is none.
///
/// @par Errors
///
/// Returns an error if `emu` or `out` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_cart(const asoboy_t *emu, asoboy_cart_t **out);

/// Inserts a game cartridge.
///
/// If a cartridge is already inserted, it will first be ejected and destroyed.
///
/// Transfers ownership of the cartridge to the emulator, which invalidates
/// `cart`.
///
/// @param emu   Emulator instance.
/// @param cart  Cartridge to insert.
///
/// @par Errors
///
/// Returns an error if `emu` or `cart` is `NULL`, in which case ownership of
/// the cartridge is not transferred.
[[nodiscard]]
asoboy_result_t asoboy_insert(asoboy_t *emu, asoboy_cart_t *cart);

/// Ejects the inserted game cartridge, if any.
///
/// Transfers ownership of the cartridge to the caller, which must destroy it
/// using `asoboy_cart_free()`.
///
/// @param emu       Emulator instance.
/// @param[out] out  Ejected cartridge, or `NULL` if none was inserted.
///
/// @par Errors
///
/// Returns an error if `emu` or `out` is `NULL`.
[[nodiscard]]
asoboy_result_t asoboy_eject(asoboy_t *emu, asoboy_cart_t **out);

/// Emulates a single cycle.
///
/// A single cycle refers to the smallest period of time modelled by the
/// emulator. This is one quarter of a machine cycle, also referred to as a
/// T-cycle.
///
/// To accurately synchronize emulated time to wall clock time, this function
/// should be called `ASOBOY_CLOCK` times per second.
///
/// @param emu  Emulator instance.
///
/// @par Errors
///
/// Returns an error if `emu` is `NULL`.
///
/// @par Example
///
/// @code
/// for (uint64_t cycle = 0; asoboy_cycle(emu) == ASOBOY_OK; cycle++) {
///     if (cycle % 64 == 0) {
///         play(asoboy_sample(emu));
///     }
///     if (asoboy_vsync(emu)) {
///         draw(asoboy_frame(emu));
///     }
/// }
/// @endcode
[[nodiscard]]
asoboy_result_t asoboy_cycle(asoboy_t *emu);

/*----------------------------------------------------------------------------*
 * Input                                                                      *
 *----------------------------------------------------------------------------*/

/// Joypad inputs.
///
/// Represents the 4 face buttons and directional inputs on the joypad.
typedef enum asoboy_button {
    /// Game button: A
    ASOBOY_BUTTON_A,
    /// Game button: B
    ASOBOY_BUTTON_B,
    /// Menu button: Select
    ASOBOY_BUTTON_SELECT,
    /// Menu button: Start
    ASOBOY_BUTTON_START,
    /// D-pad input: Right
    ASOBOY_BUTTON_RIGHT,
    /// D-pad input: Left
    ASOBOY_BUTTON_LEFT,
    /// D-pad input: Up
    ASOBOY_BUTTON_UP,
    /// D-pad input: Down
    ASOBOY_BUTTON_DOWN,
} asoboy_button_t;

/// Presses a button.
///
/// Takes effect on the next call to `asoboy_cycle()`. If the button is already
/// pressed, this is a no-op.
///
/// @param emu     Emulator instance.
/// @param button  Button to press.
///
/// @par Errors
///
/// Returns an error if `emu` is `NULL`, or if `button` is invalid.
[[nodiscard]]
asoboy_result_t asoboy_press(asoboy_t *emu, asoboy_button_t button);

/// Releases a button.
///
/// Takes effect on the next call to `asoboy_cycle()`. If the button is not
/// pressed, this is a no-op.
///
/// @param emu     Emulator instance.
/// @param button  Button to release.
///
/// @par Errors
///
/// Returns an error if `emu` is `NULL`, or if `button` is invalid.
[[nodiscard]]
asoboy_result_t asoboy_release(asoboy_t *emu, asoboy_button_t button);

/*----------------------------------------------------------------------------*
 * Audio                                                                      *
 *----------------------------------------------------------------------------*/

/// Audio sample.
///
/// Represents a pair of stereo channel outputs. Samples are 32-bit pulse-code
/// modulated floating point values that are linearly scaled between -1 and 1.
typedef struct asoboy_sample {
    /// Left channel.
    float lt;
    /// Right channel.
    float rt;
} asoboy_sample_t;

/// Samples audio output.
///
/// Returns an audio sample with internal channels already mixed. Call this as
/// needed to obtain the desired output sample rate.
///
/// @param emu  Emulator instance.
/// @return     Audio sample, or silence if `emu` is `NULL`.
[[nodiscard]]
asoboy_sample_t asoboy_sample(const asoboy_t *emu);

/*----------------------------------------------------------------------------*
 * Video                                                                      *
 *----------------------------------------------------------------------------*/

/// Clock cycles per frame.
///
/// Video frame refresh occurs every 70,224 clock cycles. When running at the
/// full 4 MiHz, this equates to a frequency of ~59.7275 Hz.
constexpr uint32_t ASOBOY_FRAME = 70224;

/// Display resolution.
constexpr struct {
    /// Width in pixels.
    uint16_t wd;
    /// Height in pixels.
    uint16_t ht;
} ASOBOY_LCD = { .wd = 160, .ht = 144 };

/// Checks if a frame is ready to be rendered.
///
/// While the display is enabled, this is true for exactly one cycle out of
/// every 70,224.
///
/// @param emu  Emulator instance.
/// @return     Whether a frame is ready, or `false` if `emu` is `NULL`.
[[nodiscard]]
bool asoboy_vsync(const asoboy_t *emu);

/// Gets the current video framebuffer.
///
/// If called before `asoboy_vsync()` is true, the frame may be partially drawn.
///
/// Pixels are stored in row-major order, as `ASOBOY_LCD.ht` rows of
/// `ASOBOY_LCD.wd` pixels. Values range from 0 (lightest) to 3 (darkest).
///
/// @param emu  Emulator instance.
/// @return     Pixel data, or `NULL` if `emu` is `NULL`. Valid until the
///             emulator is next cycled, reset, or destroyed.
[[nodiscard]]
const uint8_t *asoboy_frame(const asoboy_t *emu);

#endif /* ASOBOY_H */
