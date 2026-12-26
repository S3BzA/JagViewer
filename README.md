# JagViewer

A 3D wireframe of the Jaguar Mk 1 3.4 litre saloon: 366 parts, what each one joins, and
110 wires in their original colours. It was made to help with a restoration. It is set up for
right-hand drive, manual gearbox with overdrive, disc brakes and wire wheels.

![The whole car in see-through view, with each system in its own colour](docs/devlog/cover.jpg)

## Getting it

1. Download `JagViewer.zip` from the [latest release](https://github.com/S3BzA/JagViewer/releases/latest).
2. Right-click it and choose Extract All.
3. Open the folder and double-click `JagViewer`.

There is nothing to install. It needs Windows 10 or 11 and a graphics driver with OpenGL 3.3.
Windows may warn you the first time, because the program is not signed. If you downloaded it from
the page above, click More info, then Run anyway.

The zip has a two-page guide. The release also has a development log, which tells how it was made.

## Using it

- **Find a part:** type in the search box and press Enter. Everyday and American names work too.
- **Name a part:** click it. Click again on the same spot for the part behind, or right click for a list.
- **Follow the wiring:** pick a circuit on the right, or open the Wiring page.
- **Make more room:** hide or show the side panels with the buttons in the top corners, or press L and R.
- **Track the restoration:** set each part to Removed, On order, Refurbished or Fitted, and add notes.
  "Colour by progress" shows it on the car.

| The water pump and what it joins | The flasher circuit |
| --- | --- |
| ![The water pump in orange, with the parts it joins in gold](docs/part.png) | ![The flasher circuit in its original cable colours](docs/wire.png) |

## Making it yours

The first run asks for the car's name, registration, year, owner and paint, and a folder for its
records. The 3D car is drawn in that paint. All of it can be changed under Preferences (Ctrl and comma):

- **Your car:** the same details, plus chassis, engine, body and gearbox numbers.
- **Appearance:** dark or light, text size, and the highlight colour in lists.
- **Files:** move the car to another folder, open a different car, or set up a second one.

Each car is one folder holding `progress.json`, with the previous save kept beside it. The usual
folder is `Documents\Jaguar Mk1 Restoration`. Moving copies the files and leaves the old ones in place.
If the file has been changed on another PC sharing the folder, both sets of changes are combined;
where both changed the same thing, the PC that saves last wins.

Appearance and the choice of folder belong to the PC, in `%APPDATA%\JagViewer\settings.json`.

Paint names are ones Jaguar used in the late 1950s. The shades are matched by eye.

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

`docs/guide.html` is the source of the PDF guide, and `docs/devlog.html` of the development log, which
tells how the parts list and model were built. Print them to PDF from Edge or Chrome.
The finished program is on the releases page and not in the repository.

Setup is in `src/app/setup.rs`, Preferences in `src/app/prefs.rs`, colours in `src/theme.rs` and
saving in `src/store.rs`. The parts are in `src/parts`: one entry per part in `body.rs`, `engine.rs`, `running.rs`
and `electrical.rs`, the joins in `links.rs`, and the wires in `wiring.rs`.
`src/script.rs` replays clicks and typing for checking the program. Set `JAGUAR_DATA_DIR`
to keep test progress and settings away from the real ones.

## Taking a copy

This is here for others to see and use. You are welcome to download the program, or to copy the code and
change it for yourself. I am not taking issues, requests or contributions, so those are turned off.

## Credits and licence

The idea, the direction and the workshop manual were mine. Claude, the AI made by Anthropic, worked
out the parts and shapes and wrote the code and tests. The development log says who did what.

The code is under the [MIT licence](LICENSE). The libraries it uses are listed in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

Part names, figure numbers and page numbers refer to the Haynes workshop manual for the Jaguar saloons.
The manual is copyrighted, so none of its pages or drawings are here. You will need your own copy.

Jaguar and the leaping jaguar are trademarks of their owner. This is a private project and is not
connected with Jaguar, Haynes or Anthropic.
