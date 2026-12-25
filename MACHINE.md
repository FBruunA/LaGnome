# Sewing a LaGnome design on a Janome Memory Craft 350E

**Test on stabilized scrap first.** LaGnome checks file structure and nominal hoop bounds. A physical MC350E stitch-out is still needed to verify file acceptance, placement, pauses, thread coverage and tension.

## Choose a hoop

Select the hoop you will attach **before slicing**. The JEF records that selection even for a small design. These dimensions come from the [MC350E instruction book, pp. 37 and 39](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=39).

| Hoop | Sewing field, width × height | JEF code |
| --- | --- | --- |
| A · Standard | 126 × 110 mm | 3 |
| B · Large | 140 × 200 mm | 2 |
| C · Free arm, optional | 50 × 50 mm | 1 |

Keep a margin inside the field, especially if you shift or rotate the image. Janome's [Hoop A accessory page](https://www.janome.com/product/embroidery-hoop-a-125mm-x-110mm/) lists 125 × 110 mm. The machine's menu groups A and F, but Janome lists the [spring hoop F](https://www.janome.com/product/spring-hoop-f/) at 110 × 110 mm. LaGnome's A setting models the rectangular A field only. Check the template supplied with your actual hoop and use the machine's **Trace** function.

## Arrange colors and pauses

1. Set the order and match thread numbers to your spools. Screen swatches approximate thread colors. For matching numbers, set the machine's thread brand to **Janome** in its settings.
2. A change to another thread creates a stop automatically. Load the next color and resume with Start/Stop. Automatic cutting at a section boundary depends on the machine's cutter setting. A jump across an open area can leave a connecting thread to trim. See the [instruction book, pp. 22–23 and 26–28](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=24).
3. For an extra pause within one color, keep the same spool loaded. A viewer or machine may display a placeholder color at this pause. **Check the sequence on scrap before relying on an extra stop.** A firmware version that merges or rejects these sections may need a distinct thread number for each section, even when you keep the same physical thread.
4. For a first test, use two large shapes in different colors. Add one extra pause within the first color. Expect the first pause to retain the spool and the second to prompt a thread change. The machine should finish in the second color.

## Transfer the JEF

1. Use a compatible USB stick of **2 GB or less**. The [MC350E specifications](https://www.janome.com/wp-content/uploads/2024/10/mc350e-embroidery-specs.pdf) list no direct USB cable transfer. Janome recommends keeping at most 25 designs on the stick.
2. If the folders are missing, use the machine to save a built-in design to the stick. This creates the directory structure. Formatting erases the selected storage, so back up existing files first if you need to format.
3. On the computer, copy the exported JEF to the existing folder. An example file path is **`Embf5/MyDesign/FLOWER.JEF`**. Keep the name short and simple. Eject the stick, insert it in the MC350E, select USB memory, then MyDesign and the design. These steps follow [Janome's transfer guide, pp. 1 and 11–12](https://www.janome.com/wp-content/uploads/2024/09/transferring-designs-to-usb-stick-or-ata-card-no-software.pdf#page=12).
4. Compare the machine's hoop, size and color sections with your plan. Run **Trace** without sewing and verify clearance and orientation. If the design or hoop is wrong, stop and correct it before sewing. Follow the [machine's setup and sewing instructions](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=28) for your test.

## Export limits

- Janome specifies 64,000 stitches. LaGnome conservatively caps the complete JEF stream at **64,000 two-byte points**. One jump or section change consumes two points. Long moves are subdivided. A design near the limit can exceed it even when the displayed needle count is lower. Increase row spacing, simplify small details or reduce size.
- LaGnome allows **12 sections per file**, including extra pauses. This is a conservative application limit. A [dealer's compatibility chart](https://support.janomesewingcentre.com.au/support/solutions/articles/51000143990-guide-to-embroidery-formats-and-hoop-sizes) lists 12 colors, while the machine manual illustrates a design with 13. The exact firmware limit for imported color changes remains uncertain.
- JEF stores [stitch instructions](https://www.janome.com/create-learn/janome-embroidery-formats/). Keep a separate copy of the source artwork and project for future edits.

## Implementation notes

The writer uses center-relative positions in 0.1 mm units, inverts the screen Y axis, stores the selected hoop, and checks travel as well as needle positions. The [JEF format reference](https://edutechwiki.unige.ch/en/Embroidery_format_JEF), [OxideAV's extent measurements](https://docs.rs/oxideav-embroidery/latest/oxideav_embroidery/jef/) and [pyembroidery's JEF implementation](https://github.com/EmbroidePy/pyembroidery/blob/main/pyembroidery/JefWriter.py) document the conventions used here. The same-thread pause convention alternates the actual thread ID and zero on consecutive sections. [Janome user tests discussed by pyembroidery](https://github.com/EmbroidePy/pyembroidery/issues/115) concern another model. The convention needs confirmation on the 350E.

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
