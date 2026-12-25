# VXT

**VXT Emulator, Zerosize Audio's emulation of the Roland V-Synth XT, running on Gen 2 MPCs.**

> **This is Zerosize Audio's instrument.** The emulation, the sound and the whole look are theirs: <https://github.com/zerosize-audio/vxt>.
> L'Cronx made the MPC OS port. If you like it, thank them first.

> **Pre-release, untested on hardware.** 0.1.0 has only run in an ARM emulator. It is out for testers, and we are waiting to hear back from them. Expect faults.

![HOME](docs/img/01_HOME.png)

| | |
|---|---|
| **Version** | 0.1.0 pre-release, a port of VXT Emulator 0.3.0 |
| **Kind** | Instrument, VST2, polyphonic |
| **Runs on** | Gen 2 MPCs only (64-bit). Not the Akai Force or first-generation MPCs |
| **Tested** | **Untested on a real device**, waiting for testers. Checked in an ARM emulator only |
| **Licence** | GPL-3.0, the same as VXT Emulator |

## You need the synth's OS

VXT runs the V-Synth XT's real operating system. It belongs to Roland, who publish it for free, and it is not included. **Without it there is no sound.**

1. Download **V-Synth XT System Update Version 2.02 (PC)** from [Roland's updates page](https://www.roland.com/global/support/by_product/v-synth_xt/updates_drivers/). You get `VSYNTHXTv202.zip`. Take the PC one, not the Mac one.
2. Copy the zip, as it is, to an SD card, USB drive or the internal drive.
3. In VXT, open the **SETUP** page, press **CHOOSE THE OS ZIP** and load it.
4. **Wait.** The first start takes minutes, because the synth boots from nothing. SETUP shows how far it is. Later starts take seconds.

The 512 factory patches come with it. You do this once. The **[user guide](docs/USER_GUIDE.md)** goes through every step, including saving your own presets and importing other people's.

## Presets

- **128 built in**, made for this port.
- **Roland's 512 factory patches**, read from your own copy of the OS.
- **Your own, without a limit.** STORE adds to MY PRESETS. Banks are zips of `.p00` files, the V-Synth's own patch format.

## For testers

Please open an [issue](https://github.com/sunskiefer/VSYNTH-XT/issues) with your MPC model and MPC OS version, and tell us:

1. Does the page show, and are all 16 page tabs there?
2. Does the OS zip load, how long is the first start, and does SETUP say RUNNING?
3. What do SPEED and CPU on the SETUP page say while you play chords? Any crackling?
4. Do the Q-Links, touch and the data wheel work on every page?
5. Does the arpeggiator follow the MPC's transport and tempo?
6. Do the keys and the screen on the PANEL page answer?
7. Does a saved project come back the same?

## The pages

| | |
|---|---|
| ![PANEL](docs/img/15_PANEL.png) | ![PATCHES](docs/img/02_PATCHES.png) |
| ![OSC 1](docs/img/03_OSC_1.png) | ![COSM 1](docs/img/07_COSM_1.png) |
| ![ARP](docs/img/12_ARP.png) | ![MATRIX](docs/img/11_MATRIX.png) |

**PANEL** is the synth's front panel, with its own screen running live. All 16 pages are in [docs/img](docs/img).

## Install

On **MPC OS 3.10.1 and later**, no script is needed:

1. On the MPC, turn on Preferences, Enhancements, **External Plugin Support**.
2. Unzip `VXT-0.1.0-mpc-sdk.zip` and copy the folder `L'Cronx - VST - VXT` into `VST2 Plugins` at the top of a drive. Create `VST2 Plugins` if it isn't there.
3. Restart the MPC and add VXT to a plugin track.

For older 3.x versions and the scripted install, `VXT-0.1.0-mpc-aarch64.zip` has `install.sh` and `uninstall.sh`. Its `INSTALL.md` has the steps, by script and by hand.

The installer keeps `data/user` (your OS and presets). When you update by hand, copy the new folder over the old one; don't delete the old one first.

## What the port changes

- The original's HD editor is spread over 16 pages, in the original's order, with touch, Q-Links and the data wheel. The front panel is one page.
- A COSM block starts with working values when you choose its type. On the synth it keeps the old type's values, and some types are silent with those.
- On two COSM types, OVERDRIVE and TB FILTER, some knobs were pointed at the settings that do what their label says.
- Added: the built-in bank, MY PRESETS, a folder browser, and import by dropping files in a folder.
- The page is painted into MPC's own picture, so it also shows on late MPC OS versions.

**Not there:** audio input. MPC gives instrument plugins none, so INPUT, EXT IN and the VC-2 vocoder have nothing to work on. Loading your own samples is not built into the port's pages either; the synth's own screens and a PC card image are.

The changed files are listed in [THIRD-PARTY.txt](THIRD-PARTY.txt).

## Build it

Rust 1.97 or later, Python 3 with Pillow, and `aarch64-linux-gnu-gcc` with glibc 2.39 or older: `./build.sh`, then `./release.sh`. Control positions are in `layout/layout.txt`.

## Credits

- **Zerosize Audio:** VXT Emulator and the design
- **The Usual Suspects (gearmulator):** the ESP effects chip emulation inside it
- **L'Cronx:** the MPC OS port and the built-in presets
- **open-mpc / sd88me and contributors:** the MPC plugin wrapper and release tools
- **Vercel and basement.studio:** the Geist typefaces

Roland, V-Synth, COSM, Akai and MPC are trademarks of their owners. This project is not affiliated with or endorsed by them.
