use std::fmt::{Debug, Display};

use asoboy::arch::Block;
use asoboy::core::cart::Cartridge;
use asoboy::core::dmg::GameBoy;

/// Number of cycles after which the test is considered to have failed due to a
/// timeout error.
const TIMER: usize = 250_000_000;
/// Batch size (in cycles) between checks for success.
const BATCH: usize = 10_000;

/// Performs integration test emulation.
fn emulate(rom: &[u8], check: fn(&mut GameBoy) -> Status) -> Result<()> {
    // Instantiate a cartridge
    let cart = Cartridge::new(rom).unwrap();
    // Create an emulator instance
    let mut emu = GameBoy::new();
    // Load the cartridge
    emu.insert(cart);
    // Write in-progress sentinel
    emu.inner_mut().soc.cpu.blk.bus.write(0xa000, 0x80);

    // Loop until completion or timeout
    for cycle in 0..TIMER {
        emu.cycle();

        // Await end of batch...
        if cycle % BATCH == 0 {
            // ... then check for success or failure
            match check(&mut emu) {
                Status::Success => return Ok(()),
                Status::Failure(err) => return Err(err),
                Status::Running => continue,
            }
        }
    }

    // Fail with timeout if reached
    Err(Error::Timeout)
}

/// Check for test results.
mod check {
    use asoboy::api::cable::Cable;
    use asoboy::arch::mem::Memory;
    use asoboy::core::dmg::GameBoy;

    use super::{Error, Status};

    /// Checks serial for test results.
    ///
    /// # About
    ///
    /// Information is printed on screen in a way that needs only minimum LCD
    /// support, and won't hang if LCD output isn't supported at all.
    /// Specifically, while polling LY to wait for vblank, it will time out if
    /// it takes too long, so LY always reading back as the same value won't
    /// hang the test. It's also OK if scrolling isn't supported; in this case,
    /// text will appear starting at the top of the screen.
    ///
    /// Everything printed on screen is also sent to the game link port by
    /// writing the character to SB, then writing $81 to SC. This is useful for
    /// tests which print lots of information that scrolls off screen.
    pub fn serial(emu: &mut GameBoy) -> Status {
        // Extract serial output
        let buf = match emu.inner_mut().soc.sio.rx().fill_buf() {
            Ok(buf) => buf,
            Err(err) => return Status::Failure(err.into()),
        };
        // Calculate pass/fail conditions
        let repr = String::from_utf8_lossy(buf);
        let pass = repr.contains("Passed");
        let fail = repr.contains("Failed");
        // Report results
        if fail {
            Status::Failure(Error::Generic)
        } else if pass {
            Status::Success
        } else {
            Status::Running
        }
    }

    /// Checks screen for test results.
    ///
    /// # About
    ///
    /// Some tests only print to the screen, sending nothing to the game link
    /// port. The font is indexed by character code, so the background map at
    /// $9800-$9BFF can be read back as text.
    pub fn screen(emu: &mut GameBoy) -> Status {
        // Extract screen output
        let vram = &emu.inner().vram;
        let buf: Vec<_> = (0x1800..0x1c00)
            .map(|addr| vram.read(addr).unwrap())
            .collect();
        // Calculate pass/fail conditions
        let repr = String::from_utf8_lossy(&buf);
        let pass = repr.contains("Passed");
        let fail = repr.contains("Failed");
        // Report results
        if fail {
            Status::Failure(Error::Generic)
        } else if pass {
            Status::Success
        } else {
            Status::Running
        }
    }

    /// Checks memory for test results.
    ///
    /// # About
    ///
    /// Text output and the final result are also written to memory at $A000,
    /// allowing testing a very minimal emulator that supports little more than
    /// CPU and RAM. To reliably indicate that the data is from a test and not
    /// random data, $A001-$A003 are written with a signature: $DE,$B0,$61. If
    /// this is present, then the text string and final result status are valid.
    ///
    /// $A000 holds the overall status. If the test is still running, it holds
    /// $80, otherwise it holds the final result code.
    ///
    /// All text output is appended to a zero-terminated string at $A004. An
    /// emulator could regularly check this string for any additional
    /// characters, and output them, allowing real-time text output, rather than
    /// just printing the final output at the end.
    pub fn memory(emu: &mut GameBoy) -> Status {
        // Extract memory output
        let cpu = &emu.inner().soc.cpu;
        let res = cpu.blk.bus.read(0xa000);
        let chk = [0xa001, 0xa002, 0xa003].map(|addr| cpu.blk.bus.read(addr));
        // Calculate pass/fail conditions
        let chkd = chk == [0xde, 0xb0, 0x61];
        let done = chkd && res != 0x80;
        let pass = done && res == 0;
        let fail = done && res != 0;
        // Report results
        if fail {
            Status::Failure(Error::Errcode(res))
        } else if pass {
            Status::Success
        } else {
            Status::Running
        }
    }
}

/// Status reported by test.
enum Status {
    /// Test has passed.
    Success,
    /// Test has failed.
    Failure(Error),
    /// Test is still in progress.
    Running,
}

/// A convenient type alias for [`Result`](std::result::Result).
type Result<T, E = Error> = std::result::Result<T, E>;

/// Failure caused by test.
#[derive(thiserror::Error)]
enum Error {
    /// Test has explicitly failed.
    #[error("failure reported")]
    Generic,
    /// Test has explicitly failed with an error code.
    #[error("test failed with code: {0}")]
    Errcode(u8),
    /// An I/O error occurred.
    #[error(transparent)]
    Ioput(#[from] std::io::Error),
    /// Test has reached timeout.
    #[error("timeout exceeded")]
    Timeout,
}

impl Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

macro_rules! test {
    ($($(#[$attr:meta])* $test:ident = ($check:path, $path:tt);)*) => {
        $(
            #[test]
            $(#[$attr])*
            fn $test() -> Result<()> {
                emulate(include_bytes!($path), $check)
            }
        )*
    };
}

test! {
    cpu_instrs_cpu_instrs                          = (check::serial, "../roms/test/blargg/cpu_instrs/cpu_instrs.gb");
    cpu_instrs_individual_01_special               = (check::serial, "../roms/test/blargg/cpu_instrs/individual/01-special.gb");
    cpu_instrs_individual_02_interrupts            = (check::serial, "../roms/test/blargg/cpu_instrs/individual/02-interrupts.gb");
    cpu_instrs_individual_03_op_sp_hl              = (check::serial, "../roms/test/blargg/cpu_instrs/individual/03-op sp,hl.gb");
    cpu_instrs_individual_04_op_r_imm              = (check::serial, "../roms/test/blargg/cpu_instrs/individual/04-op r,imm.gb");
    cpu_instrs_individual_05_op_rp                 = (check::serial, "../roms/test/blargg/cpu_instrs/individual/05-op rp.gb");
    cpu_instrs_individual_06_ld_r_r                = (check::serial, "../roms/test/blargg/cpu_instrs/individual/06-ld r,r.gb");
    cpu_instrs_individual_07_jr_jp_call_ret_rst    = (check::serial, "../roms/test/blargg/cpu_instrs/individual/07-jr,jp,call,ret,rst.gb");
    cpu_instrs_individual_08_misc_instrs           = (check::serial, "../roms/test/blargg/cpu_instrs/individual/08-misc instrs.gb");
    cpu_instrs_individual_09_op_r_r                = (check::serial, "../roms/test/blargg/cpu_instrs/individual/09-op r,r.gb");
    cpu_instrs_individual_10_bit_ops               = (check::serial, "../roms/test/blargg/cpu_instrs/individual/10-bit ops.gb");
    cpu_instrs_individual_11_op_a_hl               = (check::serial, "../roms/test/blargg/cpu_instrs/individual/11-op a,(hl).gb");
    dmg_sound_dmg_sound                            = (check::memory, "../roms/test/blargg/dmg_sound/dmg_sound.gb");
    dmg_sound_rom_singles_01_registers             = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/01-registers.gb");
    dmg_sound_rom_singles_02_len_ctr               = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/02-len ctr.gb");
    dmg_sound_rom_singles_03_trigger               = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/03-trigger.gb");
    dmg_sound_rom_singles_04_sweep                 = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/04-sweep.gb");
    dmg_sound_rom_singles_05_sweep_details         = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/05-sweep details.gb");
    dmg_sound_rom_singles_06_overflow_on_trigger   = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/06-overflow on trigger.gb");
    dmg_sound_rom_singles_07_len_sweep_period_sync = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/07-len sweep period sync.gb");
    dmg_sound_rom_singles_08_len_ctr_during_power  = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/08-len ctr during power.gb");
    dmg_sound_rom_singles_09_wave_read_while_on    = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/09-wave read while on.gb");
    dmg_sound_rom_singles_10_wave_trigger_while_on = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/10-wave trigger while on.gb");
    dmg_sound_rom_singles_11_regs_after_power      = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/11-regs after power.gb");
    dmg_sound_rom_singles_12_wave_write_while_on   = (check::memory, "../roms/test/blargg/dmg_sound/rom_singles/12-wave write while on.gb");
    halt_bug                                       = (check::screen, "../roms/test/blargg/halt_bug.gb");
    instr_timing_instr_timing                      = (check::serial, "../roms/test/blargg/instr_timing/instr_timing.gb");
    #[ignore = "not supported on DMG"]
    interrupt_time_interrupt_time                  = (check::serial, "../roms/test/blargg/interrupt_time/interrupt_time.gb");
    mem_timing_individual_01_read_timing           = (check::serial, "../roms/test/blargg/mem_timing/individual/01-read_timing.gb");
    mem_timing_individual_02_write_timing          = (check::serial, "../roms/test/blargg/mem_timing/individual/02-write_timing.gb");
    mem_timing_individual_03_modify_timing         = (check::serial, "../roms/test/blargg/mem_timing/individual/03-modify_timing.gb");
    mem_timing_mem_timing                          = (check::serial, "../roms/test/blargg/mem_timing/mem_timing.gb");
    mem_timing_2_mem_timing                        = (check::memory, "../roms/test/blargg/mem_timing-2/mem_timing.gb");
    mem_timing_2_rom_singles_01_read_timing        = (check::memory, "../roms/test/blargg/mem_timing-2/rom_singles/01-read_timing.gb");
    mem_timing_2_rom_singles_02_write_timing       = (check::memory, "../roms/test/blargg/mem_timing-2/rom_singles/02-write_timing.gb");
    mem_timing_2_rom_singles_03_modify_timing      = (check::memory, "../roms/test/blargg/mem_timing-2/rom_singles/03-modify_timing.gb");
    oam_bug_oam_bug                                = (check::memory, "../roms/test/blargg/oam_bug/oam_bug.gb");
    oam_bug_rom_singles_1_lcd_sync                 = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/1-lcd_sync.gb");
    oam_bug_rom_singles_2_causes                   = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/2-causes.gb");
    oam_bug_rom_singles_3_non_causes               = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/3-non_causes.gb");
    oam_bug_rom_singles_4_scanline_timing          = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/4-scanline_timing.gb");
    oam_bug_rom_singles_5_timing_bug               = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/5-timing_bug.gb");
    oam_bug_rom_singles_6_timing_no_bug            = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/6-timing_no_bug.gb");
    oam_bug_rom_singles_7_timing_effect            = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/7-timing_effect.gb");
    oam_bug_rom_singles_8_instr_effect             = (check::memory, "../roms/test/blargg/oam_bug/rom_singles/8-instr_effect.gb");
}
