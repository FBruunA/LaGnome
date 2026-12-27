# Your first LaGnome project

[Download LaGnome](https://github.com/FBruunA/LaGnome/releases/tag/v1.0.0) · [Print these steps](LaGnome-Quick-Start.pdf) · [Machine notes](../MACHINE.md) · [Back to the project](../README.md)

Start with the included flowers. You can try different stitches, watch the thread changes and undo every experiment before connecting a USB stick.

## Open the app

| Computer | What to do |
| --- | --- |
| [Windows x64](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Windows-x64.zip) | Right-click the ZIP, choose **Extract All** and open the extracted folder. Run **LaGnome.exe**. Leave **WebView2Loader.dll** beside it. If the WebView2 runtime is missing, use [Microsoft’s Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). |
| [Mac, including Intel](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-macOS-Universal.zip) | Double-click the ZIP to extract it. Open the **LaGnome** folder, then **LaGnome.app**. The app bundle requests macOS 12.3 or later. Use an up-to-date version of macOS. |

This release has an unsigned Windows build and an unnotarized Mac build. If the operating system blocks launch, check that the ZIP came from the [release page](https://github.com/FBruunA/LaGnome/releases/tag/v1.0.0). Leave system protections enabled. You can also [build from source](../REFERENCE.md#native-builds).

**On Android** use the [illustrated phone guide](../android/README.md). Blue Garden opens on a fresh install. You can try it without connecting a drive.

## Change a whole flower in one edit

1. Choose **Open** in LaGnome and select **Blue-Garden.loom** from the extracted folder. A [fresh copy](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/Blue-Garden.loom) is always available. The original shows **6,069 stitches**, **6 spools** and **5 stops**.
2. Open **Zones**. A *zone* is one connected patch of color. Click the **Blue** swatch with the number **8**. All eight petals of the middle flower share the Wave pattern.
3. Choose **Zigzag** and click **Done** to return to Preview. The side flowers keep their curved rows. The new total should be **5,708 stitches** on the unmodified example.
4. Choose **Undo** to get Wave back. Try **Select multiple** with Blue and Aquamarine to change all three flowers together. You can also click an individual petal to add or remove it from this selection.

![The center flower has eight blue Zigzag petals. The two outer flowers keep their Scallop pattern.](images/zigzag.png)

**Can’t click a tiny area?** Press **4**, search by color, pattern or position and use the arrow keys. Press **Enter** to select the focused area. **Space** skips or restores it while the list has focus.

**Only have one spool?** Switch on **Setup → Single thread** to keep the separate shapes. Turning it off restores the previous color plan. For a solid silhouette, try **Max colors → 1** instead. Changing the color count can retrace your work, so save a copy first.

## Save and reopen a design

1. To keep the Zigzag version, select the blue petals and choose Zigzag again. Then choose **Catalogue → Save current** in the toolbar. Name the copy **Blue Garden Zigzag**. It includes your unsaved edits.
2. Return to **Catalogue**, search for **Zigzag** and click the thumbnail. The project reopens with its hoop, patterns and thread settings. Try a different fill and save again to keep both versions. Identical saves share one entry.
3. Filter by hoop, sort by **Recent** or **Name**, or star a favorite. Use **… → Rename** or **… → Remove** to change only the catalogue copy. Your original files stay untouched.

**Already have projects?** Choose **Import** and select one or more `.loom` files. LaGnome reads only your selections. A `.JEF` is a machine file and cannot be imported.

**Auto-add** is on by default in **Catalogue**. It adds an editable copy when you save a project or successfully export a JEF. Turn it off to add designs manually.

> **Save project** gives you a separate `.loom` backup. The offline catalogue belongs to this device. Clearing app data or uninstalling can erase those copies. To continue on another device, transfer the `.loom` file and use **Import** there.

### Move a collection between devices

Choose **Catalogue → Back up**. Select the whole catalogue, current results or favorites. Save the `.loombook` outside the app. It includes your artwork, design versions, names and favorites. Keep it private. One backup holds up to 5,000 designs and 512 MiB. Use search or filters to split larger collections.

Copy the file to the other device. Choose **Catalogue → Import** or **Saved → Import** on Android. The import summary tells you how many designs LaGnome added. Exact duplicates keep their local names and stars.

**Practice without touching your own files.** Import the [starter collection](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Starter.loombook) to get Blue Garden, Luna moth, LaGnome, Pattern sampler and Northern Lights. Open Northern Lights, choose **Setup → Fill pattern → Scallop** and watch the fjord change. The sky and peaks use their own zone settings. Choose **Undo** to restore Wave.

**After an unexpected exit**, start LaGnome normally. If a draft returns, use **Save project** to keep it. The last few edits may be missing. Drafts clear after a successful project save or deliberate discard.

## Try your own picture

1. **Open** a simple image. A flat logo with clear edges is easier to start with than a photo. PNG, JPEG, SVG, WebP, HEIC and TIFF are among the [supported formats](../REFERENCE.md#input-and-project-limits). Keep the original artwork.
2. In **Setup**, select the hoop that you plan to attach. LaGnome models **A** at 126 × 110 mm, **B** at 140 × 200 mm and **C** at 50 × 50 mm. Check your actual hoop template and leave clearance. [Hoop A measurements vary by reference](../MACHINE.md#choose-a-hoop).
3. Choose **Auto** for an initial preview or a profile like **Balanced woven** for woven fabric. **Bold logo** gives a denser starting point. Use **Prepare** to position the design. **Fit to hoop** enlarges it, so check the final size in millimeters.
4. Check **Remove background** before editing individual areas. Open **Trace → Quick skip** and click anything you want to leave unstitched. Click again to restore it. **Trace smoothing** rounds edges across the design. Reduce it if small lettering loses its corners.
5. Choose a **Fill pattern** for the design in **Setup**, then use **Zones** for exceptions. Use **Fill** or **Fill + outline** to see a pattern inside each shape. **Outline** and **Bean** sew edges only.
6. Click **Save project** and give the file a new name. Reopen this **.loom** file whenever you want to continue editing.

### Clean up a trace

1. **Reduce clutter first.** Open **Trace → Simplify trace**. Compare the picture and area count before and after. Try **Balanced** and **Bold**, or lower **Max colors** to group similar shades. Check lettering and eyes before choosing **Apply trace**. Retracing can reset area edits and pauses. Review the warning or use **Undo**. To keep your current trace, select the small areas at the bottom of the dialog and choose **Skip** instead.
2. **Choose what sews.** Use **Original** to compare the picture with the trace. Choose one shape, a whole color or **Select multiple**. Select again to deselect. **Skip** leaves an area bare, **Keep** restores it and **Keep only** skips everything outside the selection. Dashed areas are skipped. **Background → Keep** restores the detected paper. Transparent pixels stay empty.
3. **Correct a color.** For example, choose all blue petals, open **Change color** and pick one spool. Clear the selection and choose a single petal to give it a different thread. **Use layer color** restores its link to Threads. Turn off **Single thread** before editing individual colors.
4. **Add a black edge.** Turn on **Setup → Black outline** for the whole design, or select specific areas in **Trace** and turn on **Black outline** there. The final black stitch follows the outside and holes of the combined selection. Check the last spool and any extra stop in Preview. Start with **Fill** to avoid doubling up existing outlines.

Older projects keep their original trace. To try the new tracing on an older project, save a copy and use **Trace → Retrace with improved colors**. Use LaGnome 1.0 or later for projects with the new tracing, fills or motif sizes. Older versions can reject files in the new v4 format.

### Patterns and density

| What you want | What to choose |
| --- | --- |
| Plain rows, flowing lines or sharp angles | Tatami, Wave or Zigzag |
| Rounded rows or a winding path around a center | Scallop or Ripple |
| An open grid or cells that show fabric | Crosshatch, Diamond, Honeycomb or Lattice |
| Wood-like flowing bands, short angled ribs or squared turns | Grain, Herringbone or Steps |
| One pattern for everything using a replacement thread | After reassigning spools in **Threads**, choose **Zones → Assigned spools** and click that spool. |
| Keep the local pattern while changing fabric | Choose **Use profile** in the zone. Spacing, stitch length and other settings will follow **Setup**. |
| Keep every current setting for a particular zone | Choose **Lock all settings**. **Reset selection** removes the local settings. |

**Profile** controls how the stitches are made. **Pattern** controls how the rows look. For example, choose **Bold logo** and then **Wave**. You still have the denser Bold logo profile. If a change asks you to retrace, **Keep current cleanup** preserves the areas you already edited. **Retrace and reset** discards the affected edits.

Use **Pattern size** to change the repeat from 60% to 180% in Wave, Zigzag, Scallop, Honeycomb, Grain, Herringbone and Steps. Try 140% on larger shapes or 80% in a petal. For Ripple, use the row spacing. Zoom in to see which stitches fit. Open **? → Pattern sampler** to compare all twelve fills.

## Check the canvas while you work

Choose **Canvas** by the view controls. Pick Plain, Cotton, Linen, Denim, Knit or Toweling. For supported profiles, **Match profile** suggests a texture. Try a swatch, enter a six-digit hex value or open **Mix a custom color**. Watch the thread samples and the design together. LaGnome flags approximate matches that might disappear against the fabric.

![Northern Lights on flax-colored linen with a hint about the gold thread](images/canvas.png)

**Apply to canvas** remembers the choice on this device. **Reset** followed by **Apply to canvas** restores ivory cotton. The canvas affects only the view. Choose a **Profile** under **Setup** for changes to how the machine sews. In Preview, use **Compare** and move the divider to check the original picture against the stitch plan.

## See the finished design on your own fabric

1. Open **Try on fabric**. The sample sweatshirt appears with the full embroidery. Choose **Choose photo**, drop a photo into the preview, or use **Camera** or **Gallery** on Android.
2. Drag the design into place. Scroll or pinch to resize, then adjust rotation, tilt, the strength of the folds and the thread finish. **Before** shows the original photo.
3. For a closer size estimate, photograph the cloth straight on with a ruler beside the design area. Choose **Match a known size**. Mark the ends of a measured span and enter its length in millimeters, then choose **Match size**. On a keyboard use the arrow keys to position the crosshair and Enter to mark each end. Resizing by hand returns to **Visual estimate**.
4. Choose **Save mockup PNG** to keep the picture. Closing this view clears the garment photo from the editor. Your original project, hoop and JEF keep their dimensions. Camera angle and folds can affect the estimate. Check placement with the real hoop template.

![Blue Garden placed on the sample sweatshirt](images/try-on-fabric.png)

## Check the thread changes

Open **Threads**, match each color to a physical spool and use the arrows to reorder layers. Adjacent layers that use the same spool sew together unless you add a stop. A switch to a different spool creates a stop automatically.

Edits update the stitches automatically. Use **Slice** to refresh. Click the status at the bottom of the window to open **Design checks**. Select a row to start just before that section and choose **Play**. The numbered buttons beside the hoop show the stitches through the end of each section. **Show all** restores the full preview. Export includes the complete design. On the original Blue Garden, load Aquamarine first. At the first change you’ll need Blue. The final section uses Sunflower.

<img src="images/design-checks.png" alt="The sample starts with Aquamarine, followed by Blue, Olive Green, Pale Aqua, Vermilion and Sunflower." width="480">

Open **Run sheet → Save run sheet** on desktop and open the saved HTML in a browser to print a spool list, section counts and a picture for the machine.

**Try an optional pause on screen.** On the original example, type **1000** beside the timeline, press **Enter** and select **Pause here**. You should now see six stops. Return to stitch 1000 and choose **Unpin** to return to five stops. Changes to the stitch path can clear these pins. Add them last.

> Same-thread pauses are experimental on the 350E. The machine may display a placeholder color. Check this behavior on a separate scrap test before depending on it.

## Take the design to the 350E

For your first physical test, start with two simple shapes in different colors and no extra pauses. This release has been tested in software. A physical MC350E test is still needed.

1. Choose **Slice**. Review any messages, the dimensions beside **Stitches** and the **Edge** clearance. Play the timeline. Press **J** to show jumps between sewn areas.
2. Use **Save project** to keep the editable **.loom** on the computer. Choose **Export JEF** to make a separate machine file with a short name such as **TEST.JEF**. **Save SVG** is for the traced artwork.
3. Use a compatible USB stick of **2 GB or less**. If the folders are missing, save a built-in design from the 350E onto the stick first. Copy your file into the existing folder on the computer, for example **Embf5/MyDesign/TEST.JEF**. Eject the stick. See [Janome’s USB instructions, pp. 11–12](https://www.janome.com/wp-content/uploads/2024/09/transferring-designs-to-usb-stick-or-ata-card-no-software.pdf#page=12).
4. On the machine, choose **USB → MyDesign**, then your file. Check the hoop, size, orientation and color order. Follow [Janome’s instruction book, pp. 27–28](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=29) for the machine setup. Use the machine’s **Trace** key to check the sewing area before stitching. Stop if anything is wrong or clearance is uncertain.
5. Test on a scrap of your project fabric with the matching stabilizer. Check coverage, puckering, placement and thread changes before using your final material.

## When something looks wrong

| Symptom | First thing to try |
| --- | --- |
| A background rectangle appears | Enable **Remove background**. If the colors merge, use artwork with a transparent background. |
| Tiny details disappear | Zoom in on **Trace**, reduce smoothing and check **Advanced settings → Detail cleanup**. Save before retracing. |
| A pattern seems to do nothing | Choose **Fill + outline** and look in **Preview**. Check for local patterns in **Zones**. |
| There are more stops than expected | Check pinned stitches and layer pauses. Moving between two different spools always adds a stop. |
| Export is unavailable | Open **Check design**. Simplify the design, increase row spacing or reduce the number of sections. [File limits](../MACHINE.md#export-limits) include jumps and pauses. |
| The machine cannot find a file | Check the USB size, the **Embf5/MyDesign** folder and the **.JEF** extension. Keep your **.loom** project on the computer. |

Open **Janome 350E guide** in the toolbar or press **F1** for searchable help, including thread breaks, stabilizer and puckering. The [offline guide](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-350E-Guide.html) can also be saved to another device.
