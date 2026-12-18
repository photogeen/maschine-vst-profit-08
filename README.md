# Profit-08 for Maschine+

A CreativeCave port of **[sd88me’s mpc-vst-profit8 for MPC](https://github.com/sd88me/mpc-vst-profit8)**, adapted for the two displays, eight touch-sensitive encoders and screen buttons on standalone Maschine+. Play Prophet ’08 programs with two oscillator sections, four LFOs and a gated sequencer. Load both banks from the Sequential factory download in Chrome.

[Install with Chrome](https://photogeen.github.io/creativecave-plugins/installer/?instrument=Profit-08) · [Download the SD ZIP](https://github.com/photogeen/maschine-vst-profit-08/releases/download/v0.1.0/Profit-08-0.1.0-MaschinePlus.zip) · [CreativeCave gallery](https://photogeen.github.io/creativecave-plugins/)

![Profit-08 on the Maschine+ displays](screens/preview-1.png)

**16 starters or 256 programs · 14 pages** · No ROM required to start.

## First sounds

Touch encoder **1** for BANK or **2** for PRESET. Turn to scroll. Hold SHIFT for finer control and release to close the overlay. Use the screen buttons for sections. Press a section again to cycle through its pages.

Start with **Copper Brass** and hold a chord. Change LPF FREQ and FENV AMT together. On the two MATRIX pages assign a source, depth and destination. The public build includes 16 original CreativeCave sounds. The complete imported program retains both layers and sequencer data. The panel edits the primary layer and selected performance controls. QUALITY starts at Eco.

![Profit-08 second panel page](screens/preview-2.png)
![Profit-08 fourth panel page](screens/preview-4.png)

## Installation

**Maschine+ standalone · NativeOS 2.4 · Maschine 3.7.3 · Linux x86-64 VST3**

1. Save your project and back up your card. Enable **Custom VSTs** and **Custom Resources** under **Settings → System → Advanced** and export the built-in resources.
2. Connect the SD card to your computer. In desktop Chrome use the installer above, choose **Native Instruments**, select **Profit-08** and include **PANEL**. All private sound files stay on your computer or SD card.
3. Safely eject the card and put it back in Maschine+. Rescan Custom VSTs and reload Custom Resources. Select **Instrument → VST3 → CreativeCave → Profit-08** on the first Sound slot. Press button 4 to open PANEL.

For manual setup, extract the release ZIP, merge **Native Instruments** into the SD root and run **Setup.html** with your exported **Built-in/3.7.3**. Keep existing folders. Update shared PANEL to 1.0.3 or later for these controls. [Installation and backup guide](https://github.com/photogeen/creativecave-plugins/blob/main/INSTALL.md)

### Optional Prophet ’08 factory sounds

1. Download **Prophet_08_Programs+ReadMe.zip** from [Sequential’s Prophet ’08 sounds page](https://sequential.com/support/download/prophet-08-sounds/).
2. In the [Chrome installer](https://photogeen.github.io/creativecave-plugins/installer/?instrument=Profit-08) select Profit-08. Add the ZIP or the complete `Prophet_08_Programs_v1.0.syx` file. Chrome unpacks the two 128-program banks locally.
3. Save and restart Maschine+. Select bank 1 or 2 and turn PRESET. The 256 hardware programs replace the 16 starter slots.

The importer expects one program for every position in a two-bank SysEx dump. The generated file is `Native Instruments/VST/Profit-08.vst3/Contents/Resources/factory.dat`. Keep that file with your projects. Changing the library changes the preset positions. No Sequential programs are distributed here.

## PANEL reference

1. PLAY — BANK, PRESET, MASTER, QUALITY, LPF FREQ, RESONANCE, FENV AMT, PAN SPREAD
2. OSC 1 — OSC1 FREQ, OSC1 FINE, OSC1 SHAPE, OSC1 GLIDE, OSC1 KEYBD, SYNC 2>1, OSC MIX, NOISE
3. OSC 2 — OSC2 FREQ, OSC2 FINE, OSC2 SHAPE, OSC2 GLIDE, OSC2 KEYBD, GLIDE MODE, OSC SLOP, BEND RANGE
4. FILTER — 4 POLE, LPF KEY AMT, AUDIO MOD, FENV ATTACK, FENV DECAY, FENV SUSTAIN, FENV RELEASE, FENV VELOCITY
5. AMPLIFIER — VOICE VOLUME, VCA ENV AMT, VCA VELOCITY, AENV DELAY, AENV ATTACK, AENV DECAY, AENV SUSTAIN, AENV RELEASE
6. ENV 3 — ENV3 DEST, ENV3 AMT, ENV3 VELOCITY, ENV3 DELAY, ENV3 ATTACK, ENV3 DECAY, ENV3 SUSTAIN, ENV3 RELEASE
7. LFO 1 — LFO1 FREQ, LFO1 SHAPE, LFO1 AMT, LFO1 DEST, LFO1 KEYSYNC, MODWHEEL AMT, MODWHEEL DEST, MOD WHEEL
8. LFO 2 — LFO2 FREQ, LFO2 SHAPE, LFO2 AMT, LFO2 DEST, LFO2 KEYSYNC, VELOCITY AMT, VELOCITY DEST, PEDAL
9. LFO 3 — LFO3 FREQ, LFO3 SHAPE, LFO3 AMT, LFO3 DEST, LFO3 KEYSYNC, PRESSURE AMT, PRESSURE DEST, PITCH
10. LFO 4 — LFO4 FREQ, LFO4 SHAPE, LFO4 AMT, LFO4 DEST, LFO4 KEYSYNC, FENV DELAY, ENV3 REPEAT, PANIC
11. MATRIX A — MOD1 SOURCE, MOD1 AMT, MOD1 DEST, MOD2 SOURCE, MOD2 AMT, MOD2 DEST, FOOT AMT, FOOT DEST
12. MATRIX B — MOD3 SOURCE, MOD3 AMT, MOD3 DEST, MOD4 SOURCE, MOD4 AMT, MOD4 DEST, BREATH AMT, BREATH DEST
13. ARPEGGIO — ARPEGGIATOR, ARP MODE, BPM, CLOCK DIV, UNISON, UNISON MODE, UNISON ASSIGN, PAN
14. SEQUENCE — GATED SEQ, SEQ TRIGGER, SEQ1 DEST, SEQ2 DEST, SEQ3 DEST, SEQ4 DEST, SPLIT POINT, KEYBOARD MODE

[All panel screenshots](screens) · [Browser artwork](screens/overview.png)

## Build and credits

Use Rust with the `x86_64-unknown-linux-gnu` target and Zig 0.14.1 on PATH. Run `sh build.sh` from the repository root. The resulting bundle is under `SD/Native Instruments/VST/`. The Rust dependencies are vendored. The included offline VST3 test host takes the path to the shared object and an optional `--all` flag. The [shared PANEL scripts](https://github.com/photogeen/creativecave-plugins/tree/main/panel) are maintained in the collection repository.

Thanks to **[sd88me](https://github.com/sd88me/mpc-vst-profit8)** for the original instrument and to the Open MPC community. CreativeCave adapted the engine to VST3, mapped the controls and designed the Maschine+ panel and browser images. The [upstream revision](upstream/REVISION) identifies the original source. See [LICENSE](LICENSE) (GPL-3.0-or-later), [VST3 Rust binding notice](VST3-RS-LICENSE) and [font licence](artwork/OFL.txt). This independent project is unaffiliated with Native Instruments, Akai and the original hardware manufacturers.
