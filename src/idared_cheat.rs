/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Runtime cheat toggles for a specific guest game, driven from a host
//! floating window. Each switch writes the patched bytes into the guest's
//! memory, or restores the original bytes when turned off (default).

use std::sync::atomic::{AtomicU32, Ordering};

use crate::environment::Environment;
use crate::mem::{Mem, MutPtr};

// Toggle bits, kept in sync with the Swift floating window.
pub const CHEAT_INFINITE_HP: u32 = 1;
pub const CHEAT_HEADSHOT_KILL: u32 = 2;
pub const CHEAT_INFINITE_AMMO: u32 = 4;

const GAME_BUNDLE_ID: &str = "com.gameloft.ZombieInfection";

static TOGGLES: AtomicU32 = AtomicU32::new(0); // all off by default.

/// Called by the host floating window whenever a switch changes.
#[no_mangle]
pub extern "C" fn idared_set_cheat_toggles(bits: u32) {
    TOGGLES.store(bits, Ordering::Relaxed);
}

fn write_u32(mem: &mut Mem, addr: u32, value: u32) {
    mem.write(MutPtr::<u32>::from_bits(addr), value);
}

// ARM encodings, kept in sync with the static patch in patch_zi.py.
const PUSH_R7_LR: u32 = 0xE92D4080; // push {r7, lr}
const ADD_R7_SP: u32 = 0xE28D7000; // add r7, sp, #0
const MOV_R0_HUGE: u32 = 0xE3A0044F; // mov r0, #0x4F000000 (2^31 as float)
const BX_LR: u32 = 0xE12FFF1E; // bx lr
const HEADSHOT_ORIG_LITERAL: u32 = 0x3FD9999A; // 1.7f
const HEADSHOT_HUGE_LITERAL: u32 = 0x4F000000; // 2^31

const HP_ADDR: u32 = 0x04DDBC;
const AMMO_ADDR: u32 = 0x04B6EC;

// Headshot multipliers with a `push {r7,lr}; add r7,sp,#0` prologue.
const HEADSHOT_PROLOGUE_GETTERS: &[u32] = &[
    0x00D8698, // Zombie handgun
    0x00EE6EC, 0x00EE6C8, // ZombieChef shotgun/machinegun
    0x012B37C, 0x012B358, // CrocodileBoss shotgun/machinegun
    0x011CC58, // FreedomFighter handgun
    0x01B7FA8, 0x01B7F84, // ZombieMilitary shotgun/machinegun
    0x016C438, 0x016C414, // ZombieJuggernaut shotgun/machinegun
    0x013816C, 0x0138148, // Lion shotgun/machinegun
    0x00BFF5C, // Animal handgun
    0x01A1294, 0x01A1270, // ZombieFF shotgun/machinegun
];

// Headshot multipliers that return a float from a literal pool at addr + 8.
const HEADSHOT_LITERAL_GETTERS: &[u32] = &[
    0x00D1EEC, 0x00D1F10, // Zombie shotgun/machinegun
    0x00BDEFC, 0x00BDF10, // Animal shotgun/machinegun
];

/// Idempotently apply (or restore) the cheats for the current guest memory.
/// Called every frame; safe to call regardless of which app is running.
pub fn apply(env: &mut Environment) {
    if env.bundle.is_null() || env.mem.is_null() {
        return;
    }
    if env.bundle.bundle_identifier() != GAME_BUNDLE_ID {
        return;
    }
    let bits = TOGGLES.load(Ordering::Relaxed);
    let mem = &mut *env.mem;

    // Infinite health: CHudManager::DecreaseHealth -> bx lr (or restore push).
    write_u32(
        mem,
        HP_ADDR,
        if bits & CHEAT_INFINITE_HP != 0 { BX_LR } else { PUSH_R7_LR },
    );

    // Infinite ammo: sub r3,r3,#1 -> #0 (or restore).
    write_u32(
        mem,
        AMMO_ADDR,
        if bits & CHEAT_INFINITE_AMMO != 0 { 0x02433000 } else { 0x02433001 },
    );

    // Headshot one-hit kill.
    let headshot = bits & CHEAT_HEADSHOT_KILL != 0;
    for &a in HEADSHOT_PROLOGUE_GETTERS {
        write_u32(mem, a, if headshot { MOV_R0_HUGE } else { PUSH_R7_LR });
        write_u32(mem, a + 4, if headshot { BX_LR } else { ADD_R7_SP });
    }
    for &a in HEADSHOT_LITERAL_GETTERS {
        write_u32(
            mem,
            a + 8,
            if headshot { HEADSHOT_HUGE_LITERAL } else { HEADSHOT_ORIG_LITERAL },
        );
    }
}