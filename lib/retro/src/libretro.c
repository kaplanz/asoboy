// File:        libretro.c
// Author:      Zakhary Kaplan <https://zakhary.dev>
// Created:     31 Dec 2026
// SPDX-License-Identifier: MIT OR Apache-2.0

#include "libretro.h"

#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include <asoboy.h>

/// Audio sample divider.
///
/// Number of clock cycles between audio samples.
constexpr uint32_t AUDIO = 32;

/// Number of pixels in a frame.
constexpr size_t VIDEO = ASOBOY_LCD.wd * ASOBOY_LCD.ht;

/// Size of the largest cartridge RAM in bytes.
constexpr size_t SAVE = 0x20000;

/// Palette colours, from lightest to darkest.
static const uint32_t MONO[] = { 0xffffff, 0xaaaaaa, 0x555555, 0x000000 };

/// Joypad mapping.
static const struct {
    unsigned key;
    asoboy_button_t btn;
} KEYS[] = {
    { RETRO_DEVICE_ID_JOYPAD_B,      ASOBOY_BUTTON_B      },
    { RETRO_DEVICE_ID_JOYPAD_SELECT, ASOBOY_BUTTON_SELECT },
    { RETRO_DEVICE_ID_JOYPAD_START,  ASOBOY_BUTTON_START  },
    { RETRO_DEVICE_ID_JOYPAD_UP,     ASOBOY_BUTTON_UP     },
    { RETRO_DEVICE_ID_JOYPAD_DOWN,   ASOBOY_BUTTON_DOWN   },
    { RETRO_DEVICE_ID_JOYPAD_LEFT,   ASOBOY_BUTTON_LEFT   },
    { RETRO_DEVICE_ID_JOYPAD_RIGHT,  ASOBOY_BUTTON_RIGHT  },
    { RETRO_DEVICE_ID_JOYPAD_A,      ASOBOY_BUTTON_A      },
};

/// Button names, for the host's controls menu.
static const struct retro_input_descriptor NAMES[] = {
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_B,      "B"      },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_SELECT, "Select" },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_START,  "Start"  },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_UP,     "Up"     },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_DOWN,   "Down"   },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_LEFT,   "Left"   },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_RIGHT,  "Right"  },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_A,      "A"      },
    {},
};

/// Core state.
static struct {
    /// Emulator instance, or `NULL` if no game is loaded.
    asoboy_t *emu;
    /// Inserted cartridge, which shares its memory with the emulator.
    asoboy_cart_t *cart;
    /// Last picture drawn.
    uint32_t video[VIDEO];
    /// Saved data, which the host reads and writes directly.
    struct {
        uint8_t data[SAVE];
        /// Size in bytes, or zero if the cartridge has no battery.
        size_t len;
        /// Whether the host's data has been restored.
        bool ready;
    } save;
    /// Host callbacks.
    struct {
        retro_environment_t env;
        retro_log_printf_t log;
        retro_video_refresh_t draw;
        retro_audio_sample_batch_t play;
        retro_input_poll_t poll;
        retro_input_state_t keys;
    } fns;
} core;

/*----------------------------------------------------------------------------*
 * Logging                                                                    *
 *----------------------------------------------------------------------------*/

/// Logs a message, if supported by the host.
#define LOG(level, ...)                                                        \
    do {                                                                       \
        if (core.fns.log) {                                                    \
            core.fns.log(RETRO_LOG_##level, __VA_ARGS__);                      \
        }                                                                      \
    } while (0)

/// Forwards library messages to the host.
static void logger(
    void *, asoboy_log_level_t level, const char *scope, const char *msg
) {
    switch (level) {
        case ASOBOY_LOG_ERROR: LOG(ERROR, "%s: %s\n", scope, msg); break;
        case ASOBOY_LOG_WARN:  LOG(WARN,  "%s: %s\n", scope, msg); break;
        case ASOBOY_LOG_INFO:  LOG(INFO,  "%s: %s\n", scope, msg); break;
        default:               LOG(DEBUG, "%s: %s\n", scope, msg); break;
    }
}

/// Checks for success, logging the error and its causes on failure.
static bool check(asoboy_result_t res) {
    if (res == ASOBOY_OK) {
        return true;
    }
    const asoboy_error_t *err = asoboy_error_last();
    LOG(ERROR, "%s\n", asoboy_strerror(err));
    while ((err = asoboy_error_source(err))) {
        LOG(ERROR, "caused by: %s\n", asoboy_strerror(err));
    }
    return false;
}

/// Logs an event along with the cartridge's title.
static void report(const char *event, const asoboy_cart_t *cart) {
    asoboy_cart_header_t head;
    if (check(asoboy_cart_header(cart, &head))) {
        LOG(INFO, "%s: %s\n", event, head.about.title);
    }
}

/*----------------------------------------------------------------------------*
 * Emulator                                                                   *
 *----------------------------------------------------------------------------*/

/// Destroys the emulator, along with its cartridge.
static void destroy(void) {
    asoboy_cart_free(core.cart);
    core.cart = nullptr;
    asoboy_free(core.emu);
    core.emu = nullptr;
}

/// Checks for success, destroying the emulator on failure.
///
/// Operations on a valid instance only fail due to an internal error, after
/// which it must not be used again.
static bool guard(asoboy_result_t res) {
    if (check(res)) {
        return true;
    }
    destroy();
    return false;
}

/*----------------------------------------------------------------------------*
 * Callbacks                                                                  *
 *----------------------------------------------------------------------------*/

void retro_set_environment(retro_environment_t cb) {
    core.fns.env = cb;
}

void retro_set_video_refresh(retro_video_refresh_t cb) {
    core.fns.draw = cb;
}

// Audio is only sent in batches.
void retro_set_audio_sample(retro_audio_sample_t) {}

void retro_set_audio_sample_batch(retro_audio_sample_batch_t cb) {
    core.fns.play = cb;
}

void retro_set_input_poll(retro_input_poll_t cb) {
    core.fns.poll = cb;
}

void retro_set_input_state(retro_input_state_t cb) {
    core.fns.keys = cb;
}

/*----------------------------------------------------------------------------*
 * Lifecycle                                                                  *
 *----------------------------------------------------------------------------*/

void retro_init(void) {
    // Initialize logging
    //
    // The library keeps its logger until the process exits, so this must
    // outlive `retro_deinit()`.
    static bool hooked = false;
    struct retro_log_callback host = {};
    if (core.fns.env(RETRO_ENVIRONMENT_GET_LOG_INTERFACE, &host)) {
        core.fns.log = host.log;
        hooked = hooked || check(asoboy_log_init(logger, nullptr));
        asoboy_log_set_level(ASOBOY_LOG_INFO);
    }
}

void retro_deinit(void) {
    destroy();
    asoboy_log_set_level(ASOBOY_LOG_OFF);
    core = (typeof(core)){};
}

unsigned retro_api_version(void) {
    return RETRO_API_VERSION;
}

void retro_get_system_info(struct retro_system_info *info) {
    *info = (struct retro_system_info){
        .library_name = "asoboy",
        .library_version = asoboy_version(),
        .valid_extensions = "gb|gbc",
    };
}

void retro_get_system_av_info(struct retro_system_av_info *info) {
    *info = (struct retro_system_av_info){
        .geometry = {
            .base_width = ASOBOY_LCD.wd,
            .base_height = ASOBOY_LCD.ht,
            .max_width = ASOBOY_LCD.wd,
            .max_height = ASOBOY_LCD.ht,
            .aspect_ratio = (float)ASOBOY_LCD.wd / ASOBOY_LCD.ht,
        },
        .timing = {
            .fps = (double)ASOBOY_CLOCK / ASOBOY_FRAME,
            .sample_rate = (double)ASOBOY_CLOCK / AUDIO,
        },
    };
}

void retro_set_controller_port_device(unsigned, unsigned) {}

/*----------------------------------------------------------------------------*
 * Emulation                                                                  *
 *----------------------------------------------------------------------------*/

/// Converts an audio sample to a signed 16-bit integer.
static int16_t pcm(float sample) {
    return (int16_t)(fminf(fmaxf(sample, -1), 1) * INT16_MAX);
}

/// Forwards the host's input to the emulator.
static bool input(void) {
    for (size_t i = 0; i < sizeof(KEYS) / sizeof(*KEYS); i++) {
        bool down = core.fns.keys(0, RETRO_DEVICE_JOYPAD, 0, KEYS[i].key);
        auto send = down ? asoboy_press : asoboy_release;
        if (!guard(send(core.emu, KEYS[i].btn))) {
            return false;
        }
    }
    return true;
}

/// Converts the current frame to the host's pixel format.
static void convert(void) {
    const uint8_t *frame = asoboy_frame(core.emu);
    for (size_t i = 0; i < VIDEO; i++) {
        core.video[i] = MONO[frame[i]];
    }
}

/// Emulates until the next frame is ready, playing audio.
///
/// While the display is disabled, no frame is ever ready. Emulation then stops
/// after the length of a frame, keeping the last picture.
static bool emulate(void) {
    int16_t audio[ASOBOY_FRAME / AUDIO + 1][2];
    size_t len = 0;

    bool ready = false;
    for (uint32_t cycle = 0; cycle < ASOBOY_FRAME && !ready; cycle++) {
        if (!guard(asoboy_cycle(core.emu))) {
            return false;
        }
        if (cycle % AUDIO == 0) {
            asoboy_sample_t sample = asoboy_sample(core.emu);
            audio[len][0] = pcm(sample.lt);
            audio[len][1] = pcm(sample.rt);
            len++;
        }
        ready = asoboy_vsync(core.emu);
    }
    core.fns.play(*audio, len);

    if (ready) {
        convert();
    }
    return true;
}

/// Restores the host's saved data.
///
/// Hosts only provide it once the game has loaded, so this must wait until the
/// first frame.
static bool restore(void) {
    if (!core.save.len || core.save.ready) {
        return true;
    }
    core.save.ready = true;
    return guard(asoboy_cart_flash(core.cart, core.save.data, core.save.len));
}

/// Updates the host's saved data.
static bool save(void) {
    if (!core.save.len) {
        return true;
    }
    return guard(asoboy_cart_dump(core.cart, core.save.data, &core.save.len));
}

void retro_reset(void) {
    if (core.emu) {
        guard(asoboy_reset(core.emu));
    }
}

void retro_run(void) {
    core.fns.poll();
    if (core.emu && restore() && input() && emulate() && save()) {
        core.fns.draw(
            core.video, ASOBOY_LCD.wd, ASOBOY_LCD.ht,
            ASOBOY_LCD.wd * sizeof(*core.video)
        );
    }
}

/*----------------------------------------------------------------------------*
 * Save states                                                                *
 *----------------------------------------------------------------------------*/

size_t retro_serialize_size(void) {
    return 0;
}

bool retro_serialize(void *, size_t) {
    return false;
}

bool retro_unserialize(const void *, size_t) {
    return false;
}

/*----------------------------------------------------------------------------*
 * Cheats                                                                     *
 *----------------------------------------------------------------------------*/

void retro_cheat_reset(void) {}

void retro_cheat_set(unsigned, bool, const char *) {}

/*----------------------------------------------------------------------------*
 * Game                                                                       *
 *----------------------------------------------------------------------------*/

bool retro_load_game(const struct retro_game_info *game) {
    // Hosts may load a game without unloading the last
    destroy();
    core.save.len = 0;
    core.save.ready = false;
    if (!game) {
        LOG(ERROR, "missing game info\n");
        return false;
    }

    // Configure video
    enum retro_pixel_format format = RETRO_PIXEL_FORMAT_XRGB8888;
    if (!core.fns.env(RETRO_ENVIRONMENT_SET_PIXEL_FORMAT, &format)) {
        LOG(ERROR, "unsupported pixel format: XRGB8888\n");
        return false;
    }

    // Describe buttons
    core.fns.env(RETRO_ENVIRONMENT_SET_INPUT_DESCRIPTORS, (void *)NAMES);

    // Construct cartridge
    asoboy_cart_t *cart = nullptr;
    if (!check(asoboy_cart_new(game->data, game->size, &cart))) {
        return false;
    }

    // Construct emulator
    if (!check(asoboy_new(nullptr, 0, &core.emu))) {
        asoboy_cart_free(cart);
        return false;
    }

    // Clear picture
    memset(core.video, 0xff, sizeof(core.video));

    // Insert cartridge
    //
    // Never freed on failure, as the emulator may have already taken it.
    if (!guard(asoboy_insert(core.emu, cart))) {
        return false;
    }

    // Prepare saved data
    asoboy_cart_header_t head;
    if (!guard(asoboy_cart(core.emu, &core.cart))
        || !guard(asoboy_cart_header(core.cart, &head))) {
        return false;
    }
    if (head.extras.power) {
        core.save.len = SAVE;
        if (!save()) {
            return false;
        }
    }

    report("loaded game", core.cart);
    return true;
}

bool retro_load_game_special(
    unsigned, const struct retro_game_info *, size_t
) {
    return false;
}

void retro_unload_game(void) {
    asoboy_cart_t *cart = nullptr;
    if (core.emu && guard(asoboy_eject(core.emu, &cart))) {
        report("ejected game", cart);
        asoboy_cart_free(cart);
    }
    destroy();
    core.save.len = 0;
}

unsigned retro_get_region(void) {
    return RETRO_REGION_NTSC;
}

/*----------------------------------------------------------------------------*
 * Memory                                                                     *
 *----------------------------------------------------------------------------*/

void *retro_get_memory_data(unsigned id) {
    return retro_get_memory_size(id) ? core.save.data : nullptr;
}

size_t retro_get_memory_size(unsigned id) {
    return id == RETRO_MEMORY_SAVE_RAM ? core.save.len : 0;
}
