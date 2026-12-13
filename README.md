<h1 align="center">Rigol Ultra Sigma - Instrument Control Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-166534?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Rigol Ultra Sigma - oscilloscope control, spectrum analysis, signal generator, waveform capture</i></p>

<p align="center"><img src="./assets/cover.png" alt="Rigol Ultra Sigma on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://matthewnet4.github.io/rigol-ultra-sigma/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Rigol Ultra Sigma

Rigol Ultra Sigma is the Windows PC application from Rigol Technologies for remote control of Rigol instruments, covering oscilloscope waveform capture, DSA spectrum analysis, and signal generator setup over USB or LAN.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB |
| Network | USB 2.0 or 100 Mbps LAN | USB 3.0 or Gigabit LAN |
| Storage | 500 MB free | 2 GB free |
| Instrument link | Rigol Ultra Sigma driver installed | NI-VISA plus Ultra Sigma driver |

## Recipes

### Recipe 1: Connect an oscilloscope over LAN

Find and attach a network-scoped Rigol scope before pulling any traces.

1. Open the Instrument Manager panel from the left tree.
2. Click Search LAN and wait for the device list to populate.
3. Select your scope by IP and model, then click Connect.
4. Confirm the status indicator turns green before proceeding.

**Gotcha:** Scopes on a different subnet will not appear in Search LAN, so add the IP manually under Add Instrument.

### Recipe 2: Capture a waveform and export it as CSV

Save a single acquisition to disk for offline analysis in Excel or MATLAB.
​
1. Build a connection to your scope and open the Waveform tab.
2. Configure timebase, channel, and vertical scale from the on-screen controls.
3. Click Single to arm one acquisition and let the scope trigger.
4. Click Save and choose CSV as the output format, then set the sample range.

**Gotcha:** CSV export uses the scope's current memory depth, so a deep-memory capture can produce very large files.

### Recipe 3: Save a screen image of a running acquisition

Grab a PNG of the scope display for a test report.

1. Connect to the instrument and open the Display or Screen Capture tool.
2. Let the acquisition run or press Run/Stop to hold the frame you need.
3. Click Read Screen to pull the bitmap into the preview pane.
4. Use Save As to write a PNG or BMP to your working folder.

**Gotcha:** Screen capture returns the rendered display, not raw samples, so graticule and cursors are baked into the image.

### Recipe 4: Pull a spectrum trace from a DSA analyzer

Acquire a swept spectrum and store the trace data for comparison.

1. Search and connect to the DSA instrument from Instrument Manager.
2. Open the Spectrum or Sweep panel and set start, stop, and RBW.
3. Run a single sweep and wait for the status to show complete.
4. Export the trace via Save Trace as CSV or TXT.

**Gotcha:** Changing RBW after a sweep invalidates the stored trace, so re-sweep before exporting.

### Recipe 5: Configure the signal generator output

Set frequency, amplitude, and waveform on a connected Rigol generator.

1. Connect to the generator and open the Signal Generator control panel.
2. Pick the waveform shape (sine, square, ramp, or arbitrary) from the dropdown.
3. Enter frequency and amplitude, then click Apply to push settings to the instrument.
4. Enable Output and confirm the front-panel indicator lights.

**Gotcha:** Some generator models require the output to be off before amplitude changes take effect.

### Recipe 6: Update instrument firmware from Ultra Sigma

Flash newer firmware onto a connected instrument using the built-in updater.

1. Connect the instrument and open the Firmware Update tool.
2. Click Check Version or Browse to select a downloaded .rgl firmware file.
3. Confirm the model and version match the connected device.
4. Start the update and do not disconnect until the progress bar finishes.
​
**Gotcha:** Interrupting a firmware write can leave the instrument unbootable, so use a stable USB or LAN link.

## FAQ
​
### Can Ultra Sigma control multiple instruments at once?

Yes. Instrument Manager keeps several sessions open, and each connected scope, analyzer, or generator gets its own control panel tab.

### Which file formats can I export waveform data to?

Waveform and trace data export to CSV and TXT, while screen captures save as PNG or BMP depending on the tool used.

### Does Ultra Sigma need NI-VISA installed?

The bundled Ultra Sigma driver handles most USB connections. NI-VISA is only needed when you also use other VISA-based tools on the same PC.

### Can I script Ultra Sigma commands from outside the GUI?

The application exposes SCPI over the same USB or LAN link, so external scripts can drive the instrument while Ultra Sigma stays connected.

## Notes

Rigol Ultra Sigma and Rigol are trademarks of Rigol Technologies, Inc. Instrument compatibility, driver behavior, and available features depend on the connected model and firmware revision.

<!-- m:f2286d8166 -->
