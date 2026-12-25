# VXT user guide

VXT is VXT Emulator, Zerosize Audio's emulation of the Roland V-Synth XT, on Gen 2 MPCs. Port by L'Cronx.

**Start here:** VXT makes no sound until you give it the synth's own operating system (the "ROM"). You load it once. Part 1 shows how.

1. [Load the OS (ROM)](#1-load-the-os-rom)
2. [Play the patches](#2-play-the-patches)
3. [The quick way: drop the file in one folder](#3-the-quick-way-drop-the-file-in-one-folder)
4. [Save your own presets](#4-save-your-own-presets)
5. [Bring in presets from other people](#5-bring-in-presets-from-other-people)
6. [Back up and share](#6-back-up-and-share)
7. [The PANEL page](#7-the-panel-page)
8. [The arpeggiator](#8-the-arpeggiator)
9. [The pages](#9-the-pages)
10. [SETUP](#10-setup)
11. [If something goes wrong](#11-if-something-goes-wrong)

## What you need

One file, free from Roland:

| Download | Where |
|---|---|
| **V-Synth XT System Update Version 2.02 (PC)**, which gives you `VSYNTHXTv202.zip` | [Roland's updates page](https://www.roland.com/global/support/by_product/v-synth_xt/updates_drivers/) |

- Take the **PC** one. The Mac download is a `.sit` file, which VXT can't read.
- **Leave it zipped.**
- The USB driver and the Librarian on that page are not needed.

It belongs to Roland, so it is **not** in VXT.

## 1. Load the OS (ROM)

1. Copy `VSYNTHXTv202.zip` to an SD card, a USB drive, or the MPC's internal drive.
2. Put VXT on a track and open it.
3. Go to the **SETUP** page (the last tab).
4. Press **CHOOSE THE OS ZIP**.
5. Pick the drive, then the folder. Press a row to choose it, or turn the **data wheel** to move, and press **OPEN**. **UP** goes back.
6. Choose the zip and press **LOAD**.
7. **Wait.** SETUP shows PREPARING and STARTING with a percentage. The first time, the synth boots from nothing, and that takes minutes. Leave VXT open until it says **RUNNING**.

After that VXT keeps a picture of the started synth, so it is ready in seconds. It also keeps its own copy of the zip, so you can take the card or drive out. You never have to do this again, not for new tracks or new projects either.

## 2. Play the patches

1. Go to **PATCHES**.
2. Press the arrows on the **bank** box at the top right. **VXT** is the built-in bank, **ROLAND FACTORY** holds the 512 patches from your OS.
3. Move through the list with the data wheel, or press a name.
4. Press **LOAD**, or press the name twice.

The arrows beside the big number on HOME go to the next and previous patch.

## 3. The quick way: drop the file in one folder

If you copy files to the MPC from a computer, you can skip the buttons.

1. Find VXT's folder. It is where the plugin was installed:
   - MPC OS 3.10.1 and later: `VST2 Plugins/L'Cronx - VST - VXT/data/user/`
   - Before that: `Synths/L'Cronx - VST - VXT/data/user/`
2. Put `VSYNTHXTv202.zip` in that `user` folder. Presets (`.p00`, or zips of them) can go there too.
3. Start the MPC, or load the project again.

What the `user` folder holds afterwards:

| Name | What it is |
|---|---|
| `VSYNTHXTv202.zip` | Your OS |
| `cache/` | The started synth. It can be deleted; the next start then takes minutes again |
| `banks/` | Every preset bank, one zip each |
| `export/` | What you exported |
| `card.img` | Your PC card, if you made one |
| `imported.txt` | The list of dropped files already taken in |

## 4. Save your own presets

1. Make a sound.
2. On **PATCHES**, press **NAME**, type a name (up to 12 characters, as on the synth) and press **DONE**.
3. Press **STORE**.
4. Choose:
   - **ADD TO MY PRESETS**: keeps it as a new preset.
   - **REPLACE ... IN ...**: writes over the preset chosen in the list. This is only offered for banks you can change, not for the built-in and factory ones.

There is no limit. When MY PRESETS holds 512 sounds, VXT starts **MY PRESETS 2** by itself.

- The arpeggio, the effects and the matrix are saved with the sound.
- **REVERT** goes back to the sound as it was stored.
- **INIT** starts from a plain sound.
- Your MPC project also keeps the sound as you left it, stored or not.

**Your own patches show as 511 or 512 on the synth's screen.** VXT plays them from a spare place there and leaves the rest alone.

## 5. Bring in presets from other people

VXT reads the V-Synth's `.p00` patch files, one by one or many in a `.zip`.

- **With the buttons:** PATCHES or SETUP, **IMPORT**, choose the file. A zip becomes its own bank, named after the file. A single patch goes into MY PRESETS.
- **By hand:** put the file in `data/user/` and start the MPC or reload the project.

A patch that plays its own samples needs those samples in the synth; the `.p00` file does not hold them.

To remove a bank, select it on PATCHES, press **EXPORT**, then **DELETE BANK**. It asks once more, and the deletion is for good. The built-in bank can't be deleted.

## 6. Back up and share

- **One sound:** PATCHES, **EXPORT**, **SAVE THIS PATCH AS .P00**. It goes to `data/user/export/`. It is the synth's own format.
- **A bank:** **SAVE THE WHOLE BANK AS .ZIP**, or copy its file from `data/user/banks/`.
- **Everything:** copy the whole `data/user` folder. The installer keeps this folder when you update.

Please don't share Roland's OS or factory patches.

## 7. The PANEL page

This is the V-Synth XT's front panel. The screen is the real one, running live, and it answers to touch.

- **MODE** opens the synth's menu, **EXIT** goes back, **DEC / INC** and the arrows move.
- Turn **VALUE** in a circle with a finger, or use the data wheel. A tap on it is ENTER.
- **E1 to E8** are the eight knobs, also on the Q-Links.
- **PC CARD:** press the slot to make a card file and insert it, or to take it out. The synth keeps samples and projects there.
- **POWER** restarts the synth. What isn't stored is lost.
- **LCD CONT** makes the screen lighter or darker.
- **INPUT** does nothing: the MPC gives instruments no audio input.

## 8. The arpeggiator

1. On **ARP**, turn on **ARP**.
2. Choose how it plays: **UP, DOWN, UP&DOWN, RANDOM, NOTE-ORDER** use the notes you hold. **RHYTHM** and **PHRASE** play the notes of the lines in the grid; PHRASE moves them with the key you press.
3. **Draw** in the grid with a finger. Drawing over a step you drew takes it away. **BRUSH** is how loud a step is, or a tie.
4. **END** sets the last step. **LINE NOTE** gives the chosen line its note. **X** clears that line.

A grid with no steps plays nothing. The built-in presets all have a pattern in it, so ARP works on them straight away.

The tempo follows the MPC. To use the patch's own, set **TEMPO** on SETUP.

## 9. The pages

They follow the original's order. A page that didn't fit on the MPC's screen continues on the next tab.

| Page | What is on it |
|---|---|
| HOME | Patch, RANDOM and UNDO, the signal path, eight main knobs, PANIC |
| PATCHES | All presets |
| OSC 1, OSC 2 | ANALOG: fourteen waves. PCM: the sampled waves, with TIME and FORMNT to stretch and bend them |
| PITCH | Pitch envelopes and the oscillators' LFOs |
| MOD | How the oscillators are joined (ring, FM, sync), the structure, mono, portamento, tuning |
| COSM 1, COSM 2 | Two filter and shaper blocks, 16 types each |
| AMP | Level, envelope, and the sends to the effects |
| FX | MFX (41 types), chorus, reverb |
| MATRIX | Eight sources, two destinations each |
| ARP | The arpeggiator |
| CTRL | The pad, two knobs and the beam of the keyboard V-Synth. Matrix sources PAD, KNOB and BEAM listen to them |
| ANALYZER | Spectrum, scope, level |
| PANEL | The front panel |
| SETUP | OS, presets, settings, credits |

**Boxes with arrows:** press the left or right side to step, hold to run. After you press one, the data wheel turns it.
**Q-Links:** they turn the knobs of the page you are on.
**Z01** at the top right is the zone. A patch can have up to 16, side by side on the keyboard. Most have one.
**RANDOM** (HOME): the box above it sets which part changes, AMOUNT how far. UNDO takes it back.
**The MFX send carries the whole sound.** With MFX on and that send at 0, you hear nothing.
**P1, P2 ...** are settings whose meaning depends on the type. The original shows them the same way. The PANEL page has the synth's own names.

## 10. SETUP

| Setting | What it does |
|---|---|
| SYSTEM | V-SYNTH, or one of the two cards in the same OS: VC-1 (a D-50) and VC-2 (vocal). You play and edit the cards on the PANEL page |
| BUFFER | How far the synth runs ahead. LOWEST answers fastest. Go up if it crackles |
| TEMPO | The MPC's, or the patch's own |
| 3D MODEL | The drawing behind the pages |

These belong to the project, not to the patch. SYSTEM restarts the synth, and the first start of each card takes minutes too.

**SPEED** is how fast the synth can run on your MPC, compared with real time: 100% is just enough, so it must stay above that. **CPU** is the share of one core it uses.

## 11. If something goes wrong

| What you see or hear | What to do |
|---|---|
| VXT NEEDS ROLAND'S OS | Load `VSYNTHXTv202.zip` (part 1) |
| It stays on STARTING for minutes | Normal the first time. Watch the percentage |
| DOESN'T START | The zip is damaged or another version. Download 2.02 for PC again |
| A dropped file isn't imported | It must be directly in `data/user/`, not in a folder inside it. A file listed in `imported.txt` isn't read again: delete its line there |
| No sound, and SETUP says RUNNING | Look at VOLUME on PANEL or CTRL, then at AMP: with MFX on, its send must not be 0 |
| EXT IN is silent, and so is VC-2 | They need audio input, which the MPC doesn't give |
| Notes hang | PANIC on HOME |
| Crackling | Look at SPEED on SETUP. Set BUFFER higher and use fewer VXT tracks |
| MPC OS DOESN'T ALLOW NATIVE CODE HERE | This MPC OS blocks what VXT needs. Please report it, with your model and version |
