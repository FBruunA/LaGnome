# LaGnome 1.0 · Technical reference

[Downloads](README.md) · [First project](docs/first-project.md) · [MC350E guide](MACHINE.md) · [Build from source](#native-builds) · [Run the tests](#reproduce-the-checks)

LaGnome traces artwork into connected shapes, plans stitches and exports a Janome JEF. Windows, macOS and Android share the Rust engine. Editing, previewing and saving work locally without a service or account.

## Start here

| Platform | Getting started |
| --- | --- |
| Windows x64 | Extract the whole ZIP. Keep `WebView2Loader.dll` beside `LaGnome.exe` and start the executable. Install the [Microsoft WebView2 Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) if missing. |
| macOS | Extract the universal ZIP and open `LaGnome.app`. It includes Apple silicon and Intel executables. Use a current macOS with an up-to-date WebKit. |
| Android 10 or later · 64-bit ARM | Follow the [phone and USB guide](android/README.md). Pick artwork from **Gallery** or **Files**. Android grants access to the selected items. |

The desktop builds have no commercial signing certificates. The Mac app is ad hoc signed and has not been notarized. The operating system may ask you to verify the app or block it.

On desktop, **F1** opens the offline Janome 350E guide. **?** opens tips, shortcuts and examples. Try **Pattern sampler** to compare all [twelve fills](#profiles-and-patterns) on one spool.

## Make your own design

1. **Open** the artwork. New images start centered on hoop A, scaled proportionally to fit within 110 × 106 mm including transparent margins. LaGnome suggests the number of colors and whether to remove a flat background.
2. Select the [hoop you will attach](MACHINE.md#choose-a-hoop) and a profile. Use **Prepare** on desktop or **Arrange** on Android to move or scale the artwork. Set the size and orientation before editing individual areas.
3. In **Trace**, compare against **Original** and use **Quick skip** to exclude or restore unwanted parts. Open **Zones** to assign patterns and thread colors by area or by group.
4. In **Threads**, review actual Janome spool numbers, change the layer order and add optional pauses. A change to a different spool already creates a stop. See [colors and pauses](MACHINE.md#arrange-colors-and-pauses).
5. Slice and play the stitch path. Use **Compare** to slide between the source and sewn preview. Check jumps and narrow details. **Run sheet** shows each section in order. Select a section to preview from its start. On desktop, **Save run sheet** creates a self-contained HTML file to print.
6. Save a `.loom` project for editing. **Save SVG** exports traced shapes. **Export JEF** writes the machine instructions. Follow the [USB and test sewing steps](MACHINE.md#transfer-the-jef).

**Artwork** measures the entire source. **Stitches** measures actual needle positions. **Edge** shows their closest clearance from the selected field. A selected-zone measurement covers the selection as a whole. Leave room for placement error and fabric movement.

## Recovery

Windows and macOS maintain a local `Recovery` folder next to the catalogue with a draft for each unsaved session. Start the app without a file argument to resume an interrupted session. Active sessions hold separate file locks. Android keeps one private `files/Recovered.loom` and also requests a snapshot when the activity pauses. Recovery can miss the most recent changes. Save projects and back up your catalogue regularly.

## Design Catalogue

Open **Catalogue** on desktop or **Saved** on Android. Each device has its own offline collection. Search by name or thread, filter by hoop or **Favorites**, then sort by **Recent** or **Name**. Select a thumbnail to reopen the editable project.

| Action | What is saved |
| --- | --- |
| **Save current** | A named snapshot of the current design including unsaved edits. |
| **Auto-add** | Enabled by default. A successful project save, JEF export or verified transfer also captures the editable design. Identical project data shares a card. Changed versions coexist. |
| **Rename**, star or **Remove** | Changes the local entry. External project files stay untouched. |
| **Back up** | A `.loombook` with editable projects, embedded artwork, names, favorites and modification times. Choose the whole collection or a subset. Each backup can contain up to 5,000 designs and 512 MiB. |
| **Import** | Adds selected `.loom` projects or restores a `.loombook`. Existing copies retain their names and favorite status. Check the import summary for skipped entries. |

**Back up before clearing app data or uninstalling.** Keep a copy outside the app and treat backups like the artwork they contain. Use **Save project** for one external `.loom` file. Transfer a backup to another device and choose **Import** there to copy a collection.

Each catalogue folder contains `design.loom`, `card.json` and `preview.png`. Windows uses `%LOCALAPPDATA%\LaGnome\Catalogue`, macOS uses `~/Library/Application Support/LaGnome/Catalogue` and Android uses the app's private `files/Catalogue` folder.

## Reviewing traced areas

New images use adaptive color tracing. It checks neighboring colors to reduce blended edge stripes and background fringes. Distinct source areas can remain independently editable even when their closest Janome spool is identical. Check the result at high zoom, especially around thin lines and pale lettering.

| Goal | Action |
| --- | --- |
| Restore a background piece | **Remove background** detects similar pixels connected to the outside edge. In **Zones**, choose **Background**, select the opaque piece and choose **Keep**. Transparent pixels supply no thread color. |
| Remove specks | **Simplify trace** previews the proposed cleanup. Compare **Fine** (0.6 mm), **Balanced** (1.5 mm), **Bold** (3 mm) and **Strong** (5 mm). To preserve other edits, select small areas in the existing trace and **Skip** only those. |
| Preserve a small hole or narrow line | Lower **Detail cleanup** and inspect **Preview stitches**. Enlarge the design if the area remains too narrow to sew. A line drawing is traced around its boundaries. |
| Use one thread with internal details | Enable **Single thread**. It saves the previous multicolor setup in the project and suppresses local color assignments. Switch it off to restore the previous spools, order and remaining pins. |
| Make a silhouette | Set **Max colors** to 1. This retraces the source and merges contacting colors. Check restored background pieces and the independent black finish before relying on one spool. |
| Finish the outside in black | Use **Black outline** for all kept areas or a selection. The final running stitch follows the combined silhouette and its holes. It can add a section even in **Single thread**. |

**Detail cleanup** ranges from 0 to 6 mm. Its area threshold is the square of the value. At 1.5 mm, details below 2.25 mm² are candidates for removal. Cleanup also smooths isolated pixels, so inspect tiny gaps as well as solid areas.

### Smooth curves

**Trace smoothing** starts at 65% for new artwork. Raise it for curves or lower it toward 0% for sharper corners. Both sliders affect the whole design. The trace, SVG, fill edges and stitched outlines use the same fitted contours. Smoothing keeps area settings and colors but can change the stitch path and clear pinned pauses. Use **Undo** to recover the prior settings and pins.

## Working with zones

- **All blue areas.** Choose **Original colors** and a blue swatch, then set **Fill pattern** to Wave. This selects the active areas of that source color. Choose **Assigned spools** to group by the actual thread after recoloring, or select several blue shades with **Select multiple**.
- **One exception.** Choose that area and change only its thread or pattern. Use **Copy pattern to color** to share the motif across that source color while keeping other local settings.
- **Several areas.** Use **Select multiple** or hold Control or Command while clicking. Toggle individual shapes, or use **All areas** and remove exceptions. Use **Keep**, **Skip** or **Keep only** to control what sews.
- **Hard-to-reach details.** Open **Find individual areas** or press **4**. Search by color, number, location, pattern or skipped state. Choose **Select matches**, or browse with the arrow keys. Enter selects and Space toggles skip.
- **Linked changes.** Editing a local pattern leaves other fields linked to **Setup**. The return arrow beside a field restores its link. **Use profile** keeps the motif and any separate size choice while linking stitch type, spacing, length, angle and underlay. **Lock all settings** fixes the complete current recipe. **Reset pattern** clears the selected areas' local stitch settings.
- **One profile for many patterns.** Choose **Setup → Use profile for all patterns** to release locked profile settings across the design. This is useful on the sampler and older projects that contain full local recipes.

**Save a copy before retracing.** Resizing, rotating, mirroring or changing cleanup can redefine the areas and reset local edits. When a profile would change cleanup, **Keep current cleanup** retains the existing regions. Changing the color budget, background detection or tracing version also resets the thread order and multicolor backup. Check exact pauses again after a path change.

## Profiles and patterns

A profile sets the sewing defaults. A pattern sets the path inside filled areas. Choose **Bold logo** and **Wave** in either order to keep 0.40 mm base spacing and underlay. Switch to **Lightweight fabric** and Wave stays selected while spacing opens to 0.60 mm. Changing a motif or its size keeps the profile name. Editing a profile-controlled value can show **Custom**.

| Profile | Stitch type | Spacing | Length | Angle | Underlay | Cleanup |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| Auto · new images | Fill + outline | 0.45 mm | 3.0 mm | 0° | Off | 0.6 mm |
| Balanced woven | Fill + outline | 0.45 mm | 3.0 mm | 30° | On | 0.6 mm |
| Lightweight fabric | Fill | 0.60 mm | 2.8 mm | 45° | Off | 0.8 mm |
| Stretch knit | Fill + outline | 0.52 mm | 2.6 mm | 45° | On | 0.8 mm |
| Toweling | Fill + outline | 0.45 mm | 3.0 mm | 45° | On | 1.0 mm |
| Bold logo | Fill + outline | 0.40 mm | 2.8 mm | 0° | On | 0.6 mm |
| Outline art | Outline | Inactive | 2.0 mm | Inactive | Off | 0.4 mm |

Choose **Fill** for the interior alone, **Fill + outline** for a matching edge, **Outline** for a running border or **Bean** for a reinforced triple border. Outline and Bean remember the last selected fill while it is inactive.

### Twelve fills

Open **? → Pattern sampler** and read the four columns left to right, starting at the top. The 112 × 90 mm sampler uses hoop A and one spool with no color stops. Its local recipes use 0.72 mm base spacing, 2.6 mm length and no underlay. Change a patch in **Zones**.

| Patch | Pattern | Path | Pattern size |
| ---: | --- | --- | --- |
| 1 | Tatami · default | Staggered straight rows | — |
| 2 | Wave | Smooth, regularly undulating rows | 60–180% |
| 3 | Crosshatch | Two passes crossing at right angles | — |
| 4 | Zigzag | Rows with sharp alternating peaks | 60–180% |
| 5 | Scallop | Repeating rounded arches | 60–180% |
| 6 | Honeycomb | Open hexagonal cells | 60–180% |
| 7 | Diamond | Two passes at ±30° to the fill direction | — |
| 8 | Ripple | A spiral winding outward from the center of each area, clipped around holes | — |
| 9 | Grain | Flowing rows with varying bends | 60–180% |
| 10 | Herringbone | Interlaced diagonal runs with short returns | 60–180% |
| 11 | Lattice | Three open passes at 0°, +60° and −60° to the fill direction | — |
| 12 | Steps | A repeating right-angle stair pattern | 60–180% |

**Pattern size** defaults to 100%. Change it globally in **Setup** or just for selected areas in **Zones**. It scales repeat geometry independently of base spacing. Small repeats have minimum dimensions. A larger motif can change row pitch, stitch count and pause positions. A stored size has no effect on the five fills marked with a dash.

In **Advanced settings**, base spacing ranges from 0.30 to 1.50 mm, target stitch length from 1 to 5 mm and fill angle from 0° to 180°. Short turns and the 0.1 mm machine grid affect actual stitch length. Inspect the row target shown below the spacing field.

- Tatami and Wave use the base spacing. Ripple uses it as a radial target. Grain, Zigzag and Scallop multiply it by 1.08, 1.35 and 1.30 respectively.
- Crosshatch and Diamond use 2.7 times the base spacing per pass, with a 1 mm minimum. Lattice uses 4.2 times the spacing, with a 1.6 mm minimum.
- Honeycomb, Herringbone and Steps add the motif band height to the gap between bands. Stitch length and pattern size influence the repeat.
- Underlay adds a support pass beneath filled areas. It can show through open patterns. Check the preview and test on stabilized scrap.

### Preview on fabric

**Canvas** changes the hoop background. Choose Plain, Cotton, Linen, Denim, Knit or Toweling, then select a swatch, enter a six-digit hex color or mix your own RGB values. **Match profile** suggests a texture for supported profiles. The canvas starts with ivory cotton. The picker compares approximate thread and fabric colors in Oklab and flags very similar shades. Apply saves a texture and RGB value on the device in `Catalogue/canvas.json`. This file stays out of projects and backups. Choose Reset and Apply to return to the default.

**Try on fabric** places the stitched paths over the sample sweatshirt or your own photo. On Android you can also use **Camera** when available. Drag the design, adjust **Size in photo**, rotation and tilt, then try **Follow folds** and **Thread finish**. For scale, use **Match a known size**, mark the ends of a measured object in the same plane and enter its length in millimeters.

These are visual estimates. Camera perspective, lighting, thread and fabric movement can change the result. The preview controls leave the stitch plan and hoop unchanged. **Save mockup PNG** exports a picture. The garment photo stays out of project files and catalogue backups.

## Input and project limits

Supported input families include PNG, JPEG, BMP, GIF, TIFF, WebP, HEIC/HEIF, AVIF, SVG, ICO, TGA, Netpbm, QOI, DDS, Radiance HDR, OpenEXR and farbfeld. Individual codec variants can differ. The app reads one image per project and uses a single frame of animations and multipage files. SVG is rasterized before automatic tracing. Embed images and convert text to curves for portability. External SVG file links are ignored.

Artwork is normalized to an RGBA working copy with at most 2,400 pixels on the longest side. Most input paths allow up to 60 megapixels and 96 MiB of file data. A `.loom` project embeds the working copy as PNG and retains settings, area edits, sequence and pause locations. Keep the original artwork for future changes. JEF is an output format.

### Project compatibility

- Version 1 projects open at 0% smoothing. Version 2 supports adjustable smoothing. Use LaGnome 0.4 or newer for per-field links and multicolor backups.
- Version 3 supports precise tracing, local spool assignments, restored background areas, cleanup above 3 mm and black borders. It requires LaGnome 0.5 or later.
- Version 4 requires LaGnome 1.0 or later. New imports use adaptive tracing. Grain, Herringbone, Lattice, Steps and custom motif sizes can also require version 4.
- Opening a legacy project preserves its tracing method and the older concentric Ripple paths. Adding a new motif can upgrade the file format while retaining the original area identities. To switch tracing methods explicitly, save a copy and choose **Zones → Retrace with improved colors**. Recheck the new areas, thread assignments and pauses.

## Native builds

Use stable Rust with Cargo and the platform build tools. On Windows, use the Visual Studio C++ build tools and Windows SDK. On macOS, use Xcode command line tools. From the repository root run

```sh
cargo build --locked --release
cargo run --locked --release
```

The Windows MSVC build uses its SDK loader linkage. The supplied cross-build uses `x86_64-pc-windows-gnullvm` with LLVM MinGW, an external x64 `WebView2Loader.dll` and an embedded icon resource. For a universal Mac build compile for both `aarch64-apple-darwin` and `x86_64-apple-darwin`, combine the executables with `lipo` and use `assets/Info.plist` and `assets/icon.icns`. The desktop binary embeds the interface, guide and samples. Generate printable guide pages with `cargo run --locked --release --example pages -- <output-directory>`.

See [Android builds and tests](android/BUILD.md) for the Java activity, WebView, shared Rust library and APK packaging.

## Reproduce the checks

Use a Python virtual environment with Pillow including AVIF support, pillow-heif, pyembroidery 1.5.1 and Playwright. The following commands assume the default Cargo output directory. Use executable names ending in `.exe` on Windows.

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
python tests/studio_ui.py target/release/examples/pipeline target/release/examples/pages
python tests/fabric.py target/release/examples/pipeline target/release/examples/pages
python tests/canvas.py target/release/examples/pipeline target/release/examples/pages
```

The [independent JEF test](tests/verify_jef.py) decodes written files with pyembroidery and checks every needle position against the preview. It also checks hoop bounds, jump subdivision, section boundaries, palette IDs, point counts and printed run sheets. Its 36-case matrix pairs each of the twelve patterns with three different hoop and stitch settings. Additional exports vary only motif size or a local size override. A synthetic cutout fixture checks entire sewn segments against a hole and two slots.

These checks cover software behavior. File acceptance, same-thread stops, actual tension, coverage and placement still require a physical MC350E test. See [verification notes](AUDIT.md) and [machine limits](MACHINE.md#export-limits).

See [dependency notices](THIRD-PARTY-NOTICES.txt) and the [thread chart license](MACHINE.md#thread-chart-license). LaGnome is an independent project with no affiliation with Janome.
