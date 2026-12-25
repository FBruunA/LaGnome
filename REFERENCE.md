# LaGnome 0.6.0 · Technical reference

[Downloads](README.md) · [First project](docs/first-project.md) · [Build from source](#native-builds) · [Run the tests](#reproduce-the-checks)

A local embroidery digitizer for the Janome Memory Craft 350E. The Rust engine imports an image, traces connected shapes, plans the stitch sequence and writes JEF files. The desktop combines Tao and Wry with an embedded HTML, CSS and JavaScript interface. No server, sign-in or upload is needed.

## Start here

- **Windows x64** — Extract the full ZIP. Keep WebView2Loader.dll beside LaGnome.exe and start the executable. Install the [Microsoft WebView2 Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if missing.
- **Mac** — Extract the universal ZIP and open LaGnome.app. The binary includes Apple silicon and Intel. Use a current macOS with an up-to-date WebKit.
- These preview builds have no commercial signing certificates. The Mac app is ad hoc signed and has not been notarized. The operating system may ask you to verify the app or block it. A native source build is available below.

Use the **Janome 350E guide** toolbar button or F1 for the offline guide. The **?** button opens shortcuts and the three sample designs. See [MACHINE.md](MACHINE.md) for machine references and file conventions and [AUDIT.md](AUDIT.md) for verification details.

## Make your own design

1. Open a file or drag it onto the hoop. Clean, high-contrast shapes work best. A color budget and background removal are suggested from the image. You can override both.
2. Select hoop A, B or C and the closest fabric or artwork profile. Fit the image, then use Prepare to move or scale it. Confirm the real hoop and fabric yourself.
3. In Trace, choose **Quick skip** to exclude unwanted parts. Open **Zones** to give a shape, color or selection its own pattern. Inspect stitches inside the selection or choose **Preview stitches** for the full design.
4. Use **Single thread** to keep internal regions in one thread. Use **Max colors 1** for a silhouette. Select **Threads** to change the order, hide layers, assign Janome spools or add extra pauses. Different colors automatically produce stops.
5. Press **Slice**. Scrub or play the stitch path and check jumps. To add a precise pause, enter a stitch number or move the slider, then choose **Pause here**. To remove it, return to that stitch and press **Unpin**. Changing the stitch path can clear these pins. The status button shows warnings and section details.
6. Save a **.loom** project for editing. **Save SVG** exports traced shapes. **Export JEF** writes the machine file. See the 350E guide for USB transfer and test sewing.

## Design Catalogue

Open **Catalogue** in the desktop toolbar or **Files → Catalogue** on Android. Each device keeps its own offline collection of independent, editable project copies.

| Action | Result |
| --- | --- |
| **Save current** | Stores a named snapshot including unsaved edits inside the catalogue. It creates no external file. |
| **Auto-add** | Enabled by default. A successful project save, JEF export or JEF transfer adds the editable design. Identical saves share one entry. Changes create a new version and preserve the previous one. |
| **Import projects** | Adds one or more selected `.loom` files. LaGnome does not scan the device or import `.JEF` files. |
| **Find and reopen** | Search, filter by hoop, sort by **Recent** or **Name**, or star favorites. Select a thumbnail to reopen the project with its settings. |
| **… → Rename** or **Remove** | Affects only the selected catalogue copy. External files stay unchanged. |

Use **Save project** for an external `.loom` backup or to move work between devices. Clearing app data or uninstalling may erase local catalogue copies.

## Reviewing traced areas

New images use a higher precision palette. Source areas that map to the same Janome spool remain independently editable. Background removal uses connected edges and retains a recoverable mask of the detected opaque background. Transparent pixels remain empty. Local thread assignments override layer colors. Single thread temporarily suppresses those assignments.

**Simplify trace** compares the current regions with a proposed trace without committing edits. Detail cleanup uses a squared length threshold in square millimeters. The alternative small-area selection operates on the current regions. A black outline adds a final running stitch around the union of kept, selected areas, including holes. Review the section count after enabling it.

New traces, local thread assignments, restored background areas, cleanup over 3 mm and black borders require version 3 of the project format. Use LaGnome 0.5 or later. Older projects retain their original tracing algorithm until explicitly upgraded. Save a copy before retracing.

## Working with zones

- **One color**. Open **Zones**, click the Blue swatch and choose Wave. Every active area of that source color now follows Wave. The swatches refer to the detected, thread-matched palette. With recolored artwork, choose **Assigned spools** to group by the actual thread.
- **Several colors or hand-picked areas**. Turn on **Select multiple** or hold Control or Command while clicking. Add a second shade, toggle individual areas, or start with **All areas** and remove exceptions. Skipped regions and disabled layers stay outside the active color groups.
- **Small details**. Press **4** to find individual areas. Search for a color, pattern, number, relative location or skipped state. Use **Select all matches** or navigate with the arrow keys. Enter selects and Space toggles a region’s skipped state. The list also shows a dedicated Skip or Restore button.
- **Profile links**. A local pattern changes just the motif, leaving other values linked to Setup. Each local setting has a return arrow to follow Setup again. **Use profile** keeps the pattern and links all other fields. **Lock all settings** fixes the complete current recipe. **Reset selection** removes all local overrides. Use **Setup → Use profile for all patterns** to update old locked styles together. Older projects and the sampler open with their existing full recipes.
- **Fabric changes**. If the profile would retrace your work, choose **Keep current cleanup** to retain area identities, or review the counts before **Retrace and reset**. Recheck exact pauses after changing any stitch path. Use Undo to restore settings and pins.
- **Thread changes**. Single thread stores the previous multicolor setup inside the project. Turn it off to restore the previous palette and stops. A path change can invalidate pinned pauses. Review the finished and next spools at a stop before exporting.
- **Measurements**. Artwork includes the entire source. Stitches shows the bounding box of actual needle drops, and Edge shows the closest clearance inside the selected sewing field. The selected-zone readout covers the whole selection. Allow for fabric movement.
- **Navigation**. Use the hand tool or Shift-drag to pan. Finish moving the design before saving or exporting. If the preview is recalculating after an edit, the export shortcut waits for that revision. A later edit cancels the queued export.

Save edited projects in LaGnome 0.4 or newer to retain per-field links and the multicolor backup. Earlier versions can lose this metadata if they save the file.

## Profiles and patterns

Choose **Bold logo** and **Wave** in either order. The profile keeps 0.40 mm spacing, underlay, a 2.8 mm stitch length limit and a finishing outline. Selecting **Lightweight fabric** keeps the wave and widens the spacing to 0.60 mm. Changing a pattern alone keeps your profile name. Editing a setting that the profile controls can change the name to **Custom**. Outline and Bean remember the last selected fill while it is inactive.

Open **? → Pattern sampler** to compare eight patches with one spool and no color stops. Read each row from left to right.

| Top row | Bottom row |
| --- | --- |
| Tatami uses staggered straight rows. | Scallop makes rounded arches. |
| Wave makes smooth undulating rows. | Honeycomb forms open hexagonal cells. |
| Crosshatch crosses two passes at right angles. | Diamond crosses two passes at ±30° to the fill direction. |
| Zigzag reverses direction at sharp peaks. | Ripple clips circular rings to the zone and its holes. |

The profile supplies the base spacing. Open grids spread their passes apart, bends use extra room for sloped runs, and Honeycomb uses spacing for the gap between adjacent flats. Underlay can show through open patterns. Check Preview and try stabilized scrap. The sampler uses one local recipe per patch. Use **Trace → Edit zone** to change one, or reset that zone to follow Setup. Changing cleanup can retrace the image and clear zone edits.

The Bean option reinforces an outline with three passes. A line drawing is traced around its boundaries. A single solid connected area can be subdivided by separating colors in the source artwork before import. Projects containing the four new patterns require LaGnome 0.3 or later.

## Smoother curves in 0.2

Zoom in on **Trace** and adjust **Setup → Trace smoothing**. New designs start at 65%. Raise the setting for rounder curves or lower it for angular logos and small type. The slider in **Edit zone** also affects the entire design. Trace, SVG, fill edges and stitched outlines use the same contours. Check the stitches in Preview after adjusting the slider, especially on thin lettering.

Smoothing keeps zone recipes, skipped regions, spool assignments and color changes. Changing the setting clears pauses pinned to specific stitch numbers. Undo restores those pins. Projects saved in 0.1 open at 0% to retain their original routes and pause positions. Projects saved in 0.2 use a new format and require 0.2 or later.

## Input and project limits

Supported input families include PNG, JPEG, BMP, GIF, TIFF, WebP, HEIC/HEIF, AVIF, SVG, ICO, TGA, Netpbm, QOI, DDS, Radiance HDR, OpenEXR and farbfeld. Individual codec variants can differ. The app reads one image per project and uses a single frame of animations and multipage files. SVG is rasterized before automatic tracing. Embed linked images and convert text to curves for best portability. External file links in SVG are ignored.

Artwork is normalized to an RGBA working copy, with 2,400 pixels on the longest side at most. Most input paths allow up to 60 megapixels and 96 MiB of file data. The .loom project embeds the working copy as PNG and retains settings, region recipes, sequence and pause locations. Keep the original file. JEF is an output format. Photo gradients, thin lines, fine type, overlapping contours and tiny islands can require cleanup or artwork changes.

## Native builds

Use stable Rust with Cargo and the platform build tools. Development used Rust 1.101.0. On Windows, use the Visual Studio C++ build tools and Windows SDK. On macOS, use Xcode command line tools. From this directory run

```sh
cargo build --locked --release
cargo run --locked --release
```

The Windows MSVC build uses its SDK loader linkage. The supplied cross-build uses x86_64-pc-windows-gnullvm with LLVM MinGW, an external x64 WebView2Loader.dll and an embedded icon resource. For a universal Mac build compile for both aarch64-apple-darwin and x86_64-apple-darwin, combine the executables with lipo, and use assets/Info.plist and assets/icon.icns. The app binary contains the guide, examples and UI. Generate the separate printable HTML with `cargo run --release --example pages -- <output-directory>`.

## Reproduce the checks

Python tests use Pillow, pillow-heif, pyembroidery 1.5.1 and Playwright with its Chromium and WebKit browsers. Use the platform-specific executable filenames on Windows.

```sh
cargo test --locked --release
cargo clippy --locked --release --all-targets -- -D warnings
cargo build --locked --release --examples
python -m pip install pillow pillow-heif pyembroidery==1.5.1 playwright
python -m playwright install chromium webkit
python tests/imports.py target/release/examples/pipeline
python tests/verify_jef.py target/release/examples/pipeline
python tests/ui.py chromium
python tests/ui.py webkit
python tests/profiles.py target/release/examples/pipeline target/release/examples/pages
python tests/ux.py target/release/examples/pipeline target/release/examples/pages
python tests/areas.py target/release/examples/pipeline target/release/examples/pages
python tests/catalogue.py target/release/examples/pipeline target/release/examples/pages
python tests/guide.py target/release/examples/pipeline target/release/examples/pages
```

See THIRD-PARTY-NOTICES.txt for dependency notices. The palette attribution is in MACHINE.md. This independent project has no affiliation with Janome.
