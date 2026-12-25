# LaGnome 0.6.0 · Catalogue preview

The release passed 84 library tests, nine integration tests and ten Android adapter tests. Catalogue checks cover editable copies, exact duplicate detection, retaining earlier versions, saved favorites, disabled auto-add, damaged files, mixed imports and safe removal. The project still opens if the external original moves. A failed secondary copy leaves the verified external save intact.

The [catalogue workflow](tests/catalogue.py) ran against the Rust store in Chromium, WebKit and the Android layout. It checked the empty catalogue, saved an edited design, imported older projects, filtered, renamed and starred designs, canceled a switch, reopened copies and checked that external files survived removal. The browser test uses a temporary folder in place of native pickers.

On an Android 15 emulator the signed APK saved Blue Garden, retained the project and star after restarting, and reopened the 6,069-stitch design. Android Files imported an older Luna moth project, which reopened with 8,018 stitches, five spools and four stops. The tests also exercised the keyboard and thumbnail redraw after an edit.

The guide and area editor suites passed. An independent JEF decoder checked 73 exports with 171,280 stitches. Windows and Intel Mac launches, a physical phone, removable USB storage and a physical 350E stitch-out still need verification.

## Previous report for 0.5.0

The release build passed 79 Rust library tests and nine integration tests. A separate decoder checked 73 JEF exports with 171,280 stitches. The input suite covered 20 successful import cases and rejected malformed examples.

The new [area editor test](tests/areas.py) runs the shared Rust pipeline from Chromium, WebKit and the Android layout. A synthetic illustration went from 19 traced areas to four, including the hidden background. The test restores and skips the background, skips small areas, undoes and reapplies cleanup, assigns a local thread, checks both outline modes and reopens the saved project. It compares every sewn coordinate and color change count with an independent JEF decoder. Other tests cover touching colors, enclosed white details, antialiased edges and transparent margins.

The Android interface passed layout checks at five sizes. The signed APK launched on a fresh Android 15 emulator. A physical phone, USB transfer, Windows launch, Intel Mac launch and MC350E stitch-out still need verification. These software tests use selected fixtures and simulated interactions.

## Previous report for 0.4.0

**Release status** — Local preview. The app and exported commands were checked in software. A Windows launch, an Intel Mac launch and a physical Memory Craft 350E stitch-out remain unverified. These checks cover representative cases and edge conditions. They do not prove that every possible input works.

## What was checked

| Area | Result |
| --- | --- |
| Rust | 59 library tests and 9 integration tests passed. Release Clippy completed with warnings treated as errors. |
| Geometry | Tests include all 511 nonempty 3 × 3 masks, holes, disconnected islands, every integer fill angle from 0 to 180 degrees, rotation, mirroring, edge coordinates, high density, background noise and over-complex designs. |
| Regional stitching | Tests exercise all eight fills, running outlines and reinforced bean segments. Region changes are compared with the same recipe applied globally. Checks include unchanged neighbors, invalid or duplicate regions, exclusions and project round trips. |
| JEF interoperability | pyembroidery 1.5.1 independently decoded 73 exports. All 171,280 needle coordinates and stop locations matched the previews. The cases included 1,024 additional jump records to split long moves. Fifteen invalid or excessive jobs were rejected before writing. All 78 chart entries were compared. |
| Single-spool test | Four differently patterned zones yielded 793 stitches and no stops. Skipping one zone left 733 stitches. A pin after stitch 366 produced exactly one stop, with all 733 needle positions unchanged. |
| Image inputs | 20 successful import, slice, JEF, project reopen and SVG cases. These include HEIC, AVIF, JPEG with EXIF rotation, CMYK, TIFF, PNG, GIF, ICO, WebP, TGA, DDS, BMP, vector and grayscale variants. Five malformed files were rejected. Optional formats and every variant were not exhaustively tested. |
| Desktop interface | Chromium and WebKit each ran 115 slices through the Rust engine. Covered 980 × 680 through 1800 × 1020 layouts, placement, profiles, trace editing, smoothing, per-zone changes, color sequence, palette, one spool, playback, pauses, undo, error recovery and file actions. Native pickers were simulated in these suites. |
| Guide | The complete embedded web page and the standalone guide passed navigation, search, no-result, sizing and return-to-design checks in both engines. |
| Previous Apple silicon build | Version 0.1 passed native launch, JEF export, project save and reopen, guide, mascot, sampler and zone panel checks. The new smoothing tests for 0.2 are detailed below. |
| Release targets | Compiled Apple silicon and Intel macOS binaries and a Windows x64 GUI executable. Checked Windows imports and resources. The packaged x64 loader matched Microsoft’s 1.0.3800.47 NuGet binary by SHA-256. |

## Resolving the 26 findings

The 0.3 audit is the baseline. The table covers the 0.4 changes and representative software checks. Reproduction commands are in the [technical reference](REFERENCE.md#reproduce-the-checks). The new interface suite is in `tests/ux.py`. Guide checks are in `tests/guide.py`. User personas in the previous audit were simulations. No human sessions were conducted for this update.

| ID | Change and software verification |
| --- | --- |
| F01 | File actions wait for a finished gesture. Escape cancels a drag. A held drag sent neither Save nor Export. After release every exported coordinate matched the edited preview. |
| F02 | Changes that retrace edited areas now show affected counts. A fabric switch offers Keep current cleanup, Retrace and reset, or Cancel. Undo recovered the eight recipes, exclusion and pin in the test. |
| F03 | Sequence controls use per-layer needle counts to ignore empty rows. The skipped middle layer produced zero changes in the decoded JEF. A forced pause produced one stop in Preview. Restoring the layer produced two. |
| F04 | Single thread stores the previous order, spools, visibility and pauses with the project. Changing the single spool and reopening the file preserved the original multicolor setup. Further path edits can still invalidate pins. |
| F05 | A movement threshold separates region clicks from drags. A long drag on one tile panned without changing the exclusion list or pinned pause. |
| F06 | Stable geometry now accepts successive exclusions while recalculating. Four quick clicks, including one reversal, left exactly the two intended exclusions. Undo reversed only the last click. |
| F07 | Press 4 to find areas. Search by color, location, number, pattern or skipped state. Arrows browse, Enter selects and Space skips or restores the focused area. The new path worked by keyboard in both engines. |
| F08 | Each zone stores only the fields it overrides alongside the resolved values. Wave followed Bold logo density while locked recipes stayed fixed. Matching colors, combined selections, resets and project reopen were checked. |
| F09 | A keyboard export that commits an edit now waits for that preview revision. Another edit cancels the queued export. Entering a new width and pressing Ctrl+E sent one export with the current width. |
| F10 | Ruler gutters are reserved. Dragging from the left ruler at 244% left position and the existing pin unchanged. |
| F11 | Artwork and stitched extents are shown separately with nearest edge clearance. The one-tile test read 112 × 60 mm for artwork and 25 × 26 mm for stitches. Individual selections also show their needle bounds. |
| F12 | Project save and reopen messages now carry the actual project name. The title and Save As suggestion use it. The renamed project reopened as Revision B.loom. The source name remains in the tooltip. |
| F13 | At stitch 3,652 the timeline names both the completed Dark Green section and the next Peacock Green spool. Same-thread pauses indicate that the spool stays in place. |
| F14 | Thread controls recover focus by source layer and action after redraw. Opening a row by keyboard kept its button focused. Reorder buttons have larger hit areas. |
| F15 | The Advanced disclosure receives its native Space and Enter behavior. Space opened it without changing playback. |
| F16 | Busy transitions suspend the editor and move focus to the operation message. Typing during an injected opening delay left the design width unchanged. Cancel returned control to the editor. |
| F17 | Symptom synonyms and answer counts replace empty section matches. Broken thread, thread breaks, puckering and troubleshooting needle were tested in the embedded and standalone guide. |
| F18 | Phone navigation now tracks the scrolling window and keeps a compact chapter selector visible. Selection and scrolling were checked at 390, 720 and 721 px. |
| F19 | Single thread and Remove background now share the first Setup section. The Advanced control stays available in short windows. The compact layout was checked at 980 × 680. |
| F20 | The tab names the number of layers. The sequence reports spools, changes and stops separately. The single-thread moth retained five layers and showed one spool and no stops. |
| F21 | Base spacing is distinguished from the pattern-specific target. Crossed fills show the per-pass target and minimum. The interface showed 1.08 mm for a 0.40 mm base in Diamond. |
| F22 | Out-of-range offsets now show requested and applied measurements. Entering 100 mm produced a visible 18 mm limit. Changing to the smallest hoop showed the automatically fitted size. |
| F23 | The guide now describes returning to a pinned stitch and choosing Unpin. The timeline displays the pin count. Returning to stitch 1,000 and activating Unpin removed the mark. |
| F24 | Decimal fields and readouts share locale formatting. Entry accepts comma and point decimal separators. Unit text is larger and darker. The comma input test preserved a 1.5 mm offset. |
| F25 | The current stitch number accepts direct entry. Entering 1,000 and choosing Pause here created an exact pin. Unavailable positions and the next spool are explained beside the timeline. |
| F26 | A startup error stays visible when the fallback sample opens. Retry retains the original native path and Open another is available. The notice cleared after a valid document arrived in the injected test. |

Additional example checked separately. Blue Garden reopened with six spools, five color changes, 6,069 stitches and identical decoded needle positions to the preview. It is an editable example for inspecting pattern behavior.

## Profiles and patterns

- WebKit exercised 48 active combinations of six fill-capable profiles and eight patterns. The remaining eight checks verified that Outline art remembers the chosen pattern until fills are enabled again. Bold logo and Wave gave the same settings in either order. The combination survived a save and reopen with 0.40 mm base spacing and underlay enabled.
- The new eight-patch sampler exported as 3,701 stitches, one spool and zero stops. Adding a pause after stitch 1,850 left every coordinate unchanged. Each patch had its own interior stitching.
- Tests checked Scallop and Honeycomb against a square with a hole at all 181 integer angles and three spacing and length combinations. Additional checks covered the Honeycomb side angles and flat gaps, Diamond's two diagonal passes, and Ripple's ring spacing, clipping, seam angle and small islands. The four original patterns produced unchanged previews on the moth and gnome compared with 0.2.
- A pattern-only edit follows global density and other settings. Legacy recipes and explicitly locked fields stay fixed. Cleanup changes that affect edited areas require a decision. Undo restores the previous state. Open patterns may show the profile's underlay. Ripple has a visible line where successive rings connect. Change the seam angle to move it.

## Trace smoothing

- The same contours drive Trace, SVG export, fill boundaries and outline generation. Stitch positions are fitted to the curves, subdivided according to stitch length, then rounded to the 0.1 mm machine grid.
- In a 40 mm square SVG containing a 32 mm circle, estimated root mean square radial error along the traced contour fell from 0.062 mm at 0% to 0.015 mm at 65%. The stitched path has its own rounding and chord error. These measurements describe the software geometry only.
- At 65% and 100%, the three sample designs had no detected proper segment crossings between traced edges. Automated checks also cover coincident edges in opposite directions between neighboring colors, shared junctions, sharp square corners, a one-cell hole and two single-cell strokes.
- At 0%, the version 0.2 preview responses for the moth, gnome and original four-patch sampler matched 0.1. The default 65% previews gave 8,073, 13,751 and 3,972 stitches respectively. Projects from 0.1 open with smoothing off. New saves use project format 2. New patterns require 0.3 or later.
- JEF checks include the moth with a pause after stitch 123 at 0%, 65% and 100% in outline, fill with outline and bean modes. The interface checks confirm preservation of regions, local styles, exclusions and spool settings. Changing smoothing clears exact pins and Undo restores them.
- Smoothing can round close details and change stitch density. Inspect small lettering and narrow gaps at actual size, reduce smoothing if necessary and check a sew-out on scrap.

## Defects addressed

- Prevented design translation from changing the route, stitch count or row staggering.
- Removed scan-direction bias in cleanup and improved sampling near transparent edges and compressed backgrounds.
- Fixed outline shortcuts over separate rings and strengthened corner and hole handling.
- Corrected extra thread suggestions caused by compression in the two-color logo fixtures.
- Added RGB PNG-in-ICO and uncompressed RGB DDS handling.
- Validated stale region references and pause indices, and tested that failed exports preserve an existing file.
- Corrected guide focus, chapter highlighting and keyboard behavior after closing the dialog.

## Hardware acceptance still required

1. Run on a Windows x64 system with WebView2. Check native drag-and-drop, Open and Save dialogs, non-ASCII names, high display scaling and removable media. Verify an Intel Mac separately.
2. Start with a simple two-color shape, no extra pauses and matching stabilizer on scrap. Use an actual hoop matching the selected field. Inspect the 350E display and run its Trace key before sewing. Confirm orientation, needle clearance and section count.
3. Repeat with each available hoop and an off-center asymmetric shape. Check actual dimensions and alignment, then evaluate thread coverage, underlay, puckering, thread tails and trimming.
4. Test a separate file with one same-thread pause and two distinct colors. A placeholder thread may appear on the machine. Confirm the pause and resume behavior before using it in a real project. Repeated same-thread pauses may alternate placeholder and actual IDs.
5. Compare the pattern sampler on the intended fabric. The seven software profiles are starting points. Adjust one setting at a time.

The guide and [machine notes](MACHINE.md) include source references. The 12-section ceiling is a conservative LaGnome policy. The 64,000-point check includes jumps and control records, so the accepted number of needle drops may be lower.
