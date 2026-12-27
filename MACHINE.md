# Sewing a LaGnome design on a Janome Memory Craft 350E

**Test on stabilized scrap first.** LaGnome checks the JEF structure, thread sequence and nominal sewing field. A physical MC350E stitch-out is still needed to verify file acceptance, placement, pauses, thread coverage and tension.

[Hoops](#choose-a-hoop) · [Colors and stops](#arrange-colors-and-pauses) · [USB transfer](#transfer-the-jef) · [Limits](#export-limits) · [Troubleshooting](#if-something-looks-wrong)

## Choose a hoop

Select the hoop you will attach **before slicing**. The JEF records that selection even for a small design. These dimensions come from the [MC350E instruction book, pp. 37 and 39](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=39).

| Hoop | Sewing field, width × height | JEF code |
| --- | --- | --- |
| A · Standard | 126 × 110 mm | 3 |
| B · Large | 140 × 200 mm | 2 |
| C · Free arm, optional | 50 × 50 mm | 1 |

New artwork starts on hoop A. Check the actual hoop even if the preview fits. **Stitches** measures the sewn area and **Edge** shows its nearest nominal clearance. Keep a margin, especially after moving or rotating the design. **Try on fabric** is a visual mockup and cannot confirm placement.

Janome's [Hoop A accessory page](https://www.janome.com/product/embroidery-hoop-a-125mm-x-110mm/) lists 125 × 110 mm. The machine's menu groups A and F, but Janome lists the [spring hoop F](https://www.janome.com/product/spring-hoop-f/) at 110 × 110 mm. LaGnome's A setting models the rectangular A field only. Check the template supplied with your actual hoop.

**Trace in LaGnome** lets you edit shapes. **Trace on the MC350E** moves the carriage around the design footprint without sewing. Use the machine's check before stitching and keep the carriage area clear. See the [instruction book, p. 26](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=29).

## Arrange colors and pauses

1. **Check the artwork.** Remove unwanted background areas and assign threads in **Zones**. For one spool with the internal shapes preserved, use **Single thread**. Check **Black outline** separately. A black finish can add a final color change.
2. **Check the sewing order.** In **Threads**, match Janome thread numbers to your spools and put layers in order. Set the machine's thread brand to **Janome** for matching numbers. Screen and printed colors are approximate.
3. **Review automatic stops.** A change to another thread creates a stop. Adjacent layers using the same spool normally sew together. After a color stop, load the next spool and resume with Start/Stop. Automatic cutting at a boundary depends on the machine's cutter setting. A jump across an opening can leave a connecting thread to trim. See the [instruction book, pp. 22–23 and 26–28](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=24).
4. **Add optional pauses.** Use **Stop before this layer** to separate consecutive layers on the same spool. **Extra pauses** divides a layer by sewn stitch count, with up to three evenly spaced pauses. For an exact position, select a completed stitch on the timeline and choose **Pause here**. Return to it and choose **Unpin** to remove it. Changes to the stitch path can clear pins.
5. **Read the run sheet.** Open **Threads → Run sheet** to see actual sections, spool changes, same-thread pauses and stitch ranges. Select a row to inspect that section. On desktop, **Save run sheet** creates an HTML file you can open in a browser and print. The stitched path length excludes jumps and extra thread used for tension, tails and threading. Regenerate the sheet after editing the design.

**Same-thread pauses are experimental on the 350E.** A viewer or machine may display a placeholder color. Keep the current spool loaded for a same-thread pause. Test the sequence on scrap before relying on an extra stop. If the machine merges or rejects these sections, separate the artwork into layers with different thread numbers and keep the same physical thread where appropriate.

For a first test, use two large shapes in different colors. Add one extra pause inside the first color. The run sheet should show three sections and two stops. Expect to keep the first spool at the first stop, change thread at the second and finish in the second color.

## Transfer the JEF

Use a compatible USB stick of **2 GB or less**. The [MC350E specifications](https://www.janome.com/wp-content/uploads/2024/10/mc350e-embroidery-specs.pdf) list no direct USB cable transfer. Janome recommends keeping at most 25 designs on the stick. If the folders are missing, use the machine to save a built-in design to the stick. Formatting erases the selected storage, so back up existing files first if you need to format. See [Janome's transfer guide, pp. 1 and 11–12](https://www.janome.com/wp-content/uploads/2024/09/transferring-designs-to-usb-stick-or-ata-card-no-software.pdf#page=12).

### Windows or Mac

Choose **Export JEF** and save or copy the output to the stick's existing `Embf5/MyDesign` folder. Use a short name such as `FLOWER.JEF`. Keep `.loom` projects, `.loombook` backups, SVG traces, PNG mockups and HTML run sheets on the computer. Eject the drive before unplugging it.

### Android

1. Connect the stick through a compatible USB adapter and choose **Export**. Check the drive name and capacity. Android may list SD cards alongside USB drives.
2. Tap **Choose USB folder**. Open `Embf5 → MyDesign` and grant access with **Use this folder → Allow**. If only `Embf5` exists, grant that folder and LaGnome can create `MyDesign`.
3. Confirm **Send to** for the selected drive. **Transfer verified** means the app read back the file and matched its bytes. Machine acceptance still needs checking. Eject the stick in Android Files before disconnecting.
4. If the drive is unavailable, choose **Save JEF to Files** and copy the saved file to the stick from a compatible device. See the [phone guide](android/README.md).

### At the machine

Insert the stick, choose USB memory, open **MyDesign** and select the file. Compare the hoop, size, orientation and color sections with the run sheet. Run **Trace** without sewing and verify clearance. If the design or hoop is wrong, stop and correct it before sewing. Follow the [machine's setup and sewing instructions](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=28) for your test.

## Export limits

- **64,000 JEF points.** Janome specifies 64,000 stitches. LaGnome conservatively caps the complete stream at 64,000 two-byte points. A sewn stitch costs one point, a jump record or section change costs two and the end record costs one. Long jumps can require multiple records. The point count can exceed the limit even when the displayed needle count is lower.
- **12 sections per file.** Count every run-sheet row, including same-spool pauses. This is a conservative application limit. A [dealer's compatibility chart](https://support.janomesewingcentre.com.au/support/solutions/articles/51000143990-guide-to-embroidery-formats-and-hoop-sizes) lists 12 colors, while the machine manual illustrates a design with 13. The exact firmware limit for imported color changes remains uncertain.
- **Nominal hoop bounds.** Every needle position and travel endpoint must lie inside the selected sewing field. JEF stores [stitch instructions](https://www.janome.com/create-learn/janome-embroidery-formats/). Keep a separate copy of the source artwork and project for future edits.

## If something looks wrong

| Symptom | What to check |
| --- | --- |
| **Check design** blocks export | Open the warning and fix the reported issue. Recenter or reduce a design that exceeds the hoop. Reduce sections by removing pauses or grouping adjacent layers on the same thread. |
| Too many JEF points | Increase base spacing, simplify tiny areas or make the design smaller. Compare [fill patterns](REFERENCE.md#profiles-and-patterns) and review the new stitch count before adding pauses again. |
| **Review notes** reports missing details | Inspect the sewn preview. Enlarge the design or lower cleanup for thin shapes. An outline may fit where fill rows cannot. |
| A color or background piece is wrong | Open **Trace → Zones**, compare with **Original**, and use **Skip**, **Keep** or a local Janome spool assignment. A different cleanup or color budget can reset those edits. |
| A line crosses an opening | Check whether it is a jump or a sewn segment. Jump threads may need trimming. If stitches enter a hole, check the trace, lower cleanup or smoothing and preview again. |
| The file is missing on the machine | Verify the drive size, short `.JEF` filename and `Embf5/MyDesign` location. Check the selected hoop and try a small two-color test file. |
| Thread changes differ from the run sheet | Confirm the machine's thread brand, review same-spool placeholders and try a file with only automatic changes. Stop if the machine's sequence is unclear. |

## Implementation notes

The writer uses center-relative positions in 0.1 mm units, inverts the screen Y axis, stores the selected hoop and checks travel as well as needle positions. The [JEF format reference](https://edutechwiki.unige.ch/en/Embroidery_format_JEF), [OxideAV's extent measurements](https://docs.rs/oxideav-embroidery/latest/oxideav_embroidery/jef/) and [pyembroidery's JEF implementation](https://github.com/EmbroidePy/pyembroidery/blob/main/pyembroidery/JefWriter.py) document the conventions used here. The same-thread pause convention alternates the actual thread ID and zero on consecutive sections. [Janome user tests discussed by pyembroidery](https://github.com/EmbroidePy/pyembroidery/issues/115) concern another model. The convention needs confirmation on the 350E.

## Thread chart license

The 78 thread swatches and catalog labels are adapted from [pyembroidery's JEF palette](https://github.com/EmbroidePy/pyembroidery/blob/main/pyembroidery/EmbThreadJef.py).

```text
MIT License

Copyright (c) 2018

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
