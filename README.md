# JagViewer

A 3D wireframe of the Jaguar Mk 1 3.4 litre saloon: 366 parts, what each one joins, and
110 wires in their original colours. Set up for right-hand drive, manual gearbox with
overdrive, disc brakes and wire wheels.

Run `dist\JagViewer.exe`. It is a single file and can be copied to another
Windows 10 or 11 PC. It needs a graphics driver with OpenGL 3.3.

## Using it

- **Find a part:** type in the search box and press Enter. Everyday and American names work too.
- **Name a part:** click it. Click again on the same spot for the part behind, or right click for a list.
- **Follow the wiring:** pick a circuit on the right, or open the Wiring page.
- **Track the restoration:** set each part to Removed, On order, Refurbished or Fitted, and add notes.
  "Colour by progress" shows it on the car.

Progress is saved in `Documents\Jaguar Mk1 Restoration\progress.json`, with the previous
save kept beside it. Copy that folder to back it up or move it to another PC.

## How far to trust it

- Shapes are simplified. Overall size, wheelbase and track follow the published dimensions.
  Positions are scaled from the drawings in the manual, or estimated. Do not measure from the model.
- Parts whose position is a guess say so in their details.
- Wiring is copied by hand from Haynes Fig 10.50 (page 213) and has been checked twice. Routes follow Fig 10.54
  (page 217). Check it against the manual and the car before connecting anything.
- The car is 12 volt **positive earth**.

## Building it

    cargo build --release
    cargo test

This needs Rust and, from the Visual Studio Installer, "Desktop development with C++"
including a Windows SDK.

`docs/guide.html` is the source of the PDF guide: print it to PDF from Edge or Chrome.
The finished exe, the shared zip and the scanned Haynes manual are not in the repository.

The parts are in `src/parts`: one entry per part in `body.rs`, `engine.rs`, `running.rs`
and `electrical.rs`, the joins in `links.rs`, and the wires in `wiring.rs`.
`src/script.rs` replays clicks and typing for checking the program. Set `JAGUAR_DATA_DIR`
to keep test progress away from the real file.
