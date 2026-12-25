# LaGnome for Android

Make a Janome Memory Craft 350E design on your phone. Choose a picture, check the stitch preview and send a JEF to a USB stick. You can try the flower design immediately, even without a drive.

**[Download the signed APK](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/LaGnome-Android-arm64.apk)** · [Preview and checksums](https://github.com/FBruunA/LaGnome/releases/tag/v0.6.0-preview.1) · [Skip to USB transfer](#send-to-a-usb-stick)

<p align="center">
  <img src="images/home.png" width="31%" alt="Blue Garden on hoop A with its stitch timeline and Drive linked indicator">
  <img src="images/zones.png" width="31%" alt="Eight blue petals selected with controls to keep, skip, recolor and outline them">
  <img src="images/export.png" width="31%" alt="The export screen identifies the linked test drive, JEF name and destination">
</p>

## Install on your phone

1. Use a phone or tablet running **Android 10 or later on 64-bit ARM** with an up-to-date Android System WebView. This preview is distributed directly on GitHub.
2. Open the download link above on your phone. Tap **LaGnome-Android-arm64.apk** in Downloads. If Android asks about installing from this source, review the source first. You can switch that permission back off after installation. Keep Play Protect enabled. See [Google’s installation guidance](https://support.google.com/android/answer/9457058).
3. Open **LaGnome**. The first design is **Blue Garden**. For offline help at any time, tap **Files → Using LaGnome on Android** or **Files → Janome 350E guide**.

## Try changing just the blue petals

Tap **Zones → Blue → Zigzag**. All eight blue petals change together. Tap **Done** to see the new **5,708** stitches. **Undo** brings back Wave and the original **6,069** stitches. You can return to this example through **Files → Sample designs → Blue Garden**.

- Touch a single shape in **Zones** to change it on its own. Use **Find individual areas** for tiny shapes.
- To combine colors, turn on **Select multiple**, tap each swatch and choose **Edit … areas**. Tap **Colors** to choose again.
- Swipe up on a panel title for more room. Tap **Done** to return to the design. Rotate the phone to put controls beside the hoop.

## Keep designs on your phone

<img src="images/catalogue.png" width="290" alt="The Android Catalogue with four examples, search, hoop filters and a starred Blue Garden">

1. Tap **Files → Catalogue → Save current**. Give the design a name to keep a copy with your unsaved edits. To bring in older work, tap **Import projects** and pick one or more `.loom` files. LaGnome reads only the files you pick. JEF files cannot be imported.
2. In **Catalogue**, search by name, filter by hoop or sort by **Recent** or **Name**. Tap a thumbnail to edit the design with its settings intact.
3. Tap the star to mark a favorite. Use **… → Rename** or **… → Remove** to change only the catalogue copy.

**Auto-add** is on by default. Saving a project or successfully exporting or transferring a JEF adds an editable copy. Changed designs keep their earlier versions. Identical saves share one entry.

**Back up important work with Files → Save project.** The offline catalogue stays on this phone. Clearing app data or uninstalling can erase it. Copy the saved `.loom` file to another device to continue there.

## Make your own design

1. **Pick a picture.** Tap **Gallery** to see thumbnails and select one photo. LaGnome receives only the picture you select. If the photo picker is unavailable, Android Files opens. For SVG artwork or an existing project, use **Files → Open from Files**. Flat graphics and transparent PNGs are good first projects. JPEG, HEIC, WebP, AVIF, BMP, GIF and TIFF are also supported. Use one frame or page. For large photos, crop to the subject first.
2. **Choose the real hoop and fabric.** Open **Setup**, select **A** standard, **B** large or **C** free arm, then choose a profile. Start with **Auto** if unsure. Pick **Bold logo** and then **Wave** to keep the denser profile with curved rows. A pattern change alone preserves the profile.
3. **Check the outline.** In **Arrange**, drag the design or a corner to move or resize it. Pinch to zoom. **Fit to hoop** leaves a small margin. In **Trace**, choose **Quick skip** and tap unwanted parts. Tap again to restore them. Inspect spaces inside letters and try **Setup → Trace smoothing** for rough edges.
4. **Choose the thread plan.** Different colors create stops automatically. Open **Threads** to review the order. The first spool goes on before sewing, so the six-color sample has five changes. For one spool, turn on **Setup → Single thread**. To make a solid silhouette, try **Max colors 1** with **Fill** and **Remove background** instead.
5. **Preview every section.** Tap **Done**, then play the timeline. Dragging in Preview moves the view. To add an extra pause, expand the timeline with its arrow, choose a stitch inside a section and tap **Pause here**. Set these pauses last because edits can change stitch positions. Same-thread pauses are experimental. Test them on scrap.
6. **Keep a project.** Choose **Files → Save project** for an editable `.loom` copy. You can reopen it on Android, Windows or Mac. **Save traced SVG** keeps the shapes. **Export** creates the machine’s `.JEF` file. Recovery after switching apps is best effort, so save important work yourself.

## Clean up a trace

1. **Reduce clutter first.** Open **Trace → Simplify trace**. Compare the picture and area count before and after. Try **Balanced** and **Bold**, or lower **Max colors** to group similar shades. Check lettering and eyes before choosing **Apply trace**. Retracing can reset area edits and pauses. Review the warning or use **Undo**. To keep your current trace, select the small areas at the bottom of the dialog and choose **Skip** instead.
2. **Choose what sews.** Use **Original** to compare the picture with the trace. Choose one shape, a whole color or **Select multiple**. Select again to deselect. **Skip** leaves an area bare, **Keep** restores it and **Keep only** skips everything outside the selection. Dashed areas are skipped. **Background → Keep** restores the detected paper. Transparent pixels stay empty.
3. **Correct a color.** For example, choose all blue petals, open **Change color** and pick one spool. Clear the selection and choose a single petal to give it a different thread. **Use layer color** restores its link to Threads. Turn off **Single thread** before editing individual colors.
4. **Add a black edge.** Turn on **Setup → Black outline** for the whole design, or select specific areas in **Trace** and turn on **Black outline** there. The final black stitch follows the outside and holes of the combined selection. Check the last spool and any extra stop in Preview. Start with **Fill** to avoid doubling up existing outlines.

Older projects keep their original trace. To try the new tracing on an older project, save a copy and use **Trace → Retrace with improved colors**. Open projects using the new features with LaGnome 0.5 or later.

## Send to a USB stick

Use a phone that supports USB storage, an OTG adapter if needed and a compatible stick **up to 2 GB**. Janome recommends keeping **25 designs or fewer** on the stick. See [Janome’s USB guide, pages 1 and 11–12](https://www.janome.com/wp-content/uploads/2024/09/transferring-designs-to-usb-stick-or-ata-card-no-software.pdf#page=11).

1. **Prepare the stick once.** On the 350E, open a built-in design, select Edit and save it to the stick to create the folders. Wait for saving to finish before removing it. Formatting erases files.
2. **Connect it to the phone.** Wait for the drive to appear in Android Files. Tap **Export** or the drive indicator. Check the name and capacity, especially if your phone also has an SD card. The screenshots show the emulator’s virtual SD card. Your drive will have its own name.
3. **Allow the destination.** Tap **Choose USB folder**. In Android Files open the stick and go to **Embf5 → MyDesign → Use this folder → Allow**. If the top level is blocked or the folders are missing, create a folder named **Embf5** at the top of the stick and grant access there. LaGnome can create **MyDesign** inside it. The app remembers the folder for that drive. **Forget access** removes the link.
4. **Send and verify.** Choose a short name such as **FLOWER** and tap **Send to** followed by the drive name. LaGnome adds a number if the name is taken. Wait for **Transfer verified** and note the final filename. LaGnome reads the file back and compares every byte.
5. **Eject and check.** Eject the drive in Android before unplugging it. Insert it into the 350E and choose **USB memory → MyDesign → FLOWER.JEF** using your actual filename. Confirm the attached hoop, orientation and color order. Run the machine’s **Trace** check for clearance. Test on stabilized scrap before using the final fabric. See the [350E instruction book](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=28).

## If something goes wrong

- **Picture missing from Gallery?** Try **Files → Open from Files**, or save a local PNG or JPEG copy. Keep images under 60 megapixels and files under 96 MB.
- **Export unavailable?** Tap the dimensions or the check icon in Preview. Fit the design to the selected hoop, reduce colors or pauses, or use wider spacing. LaGnome allows up to 12 sections and checks the encoded 64,000-point limit including jumps.
- **Drive missing or read-only?** Check Android Files, the adapter and the phone’s OTG setting, then tap **Refresh**. If Android exposes the stick only through a different file manager, use **Save JEF to Files**. Copy that JEF to `Embf5/MyDesign` using the file manager or a computer.
- **Verification failed?** Leave that copy unused. Check free space, reconnect the stick and use **Change folder** to grant access again. Retry with a fresh name.
- **350E cannot find the file?** Check the folder, short filename, drive size and extension. Try the stick with a built-in design saved from the machine. Keep projects and SVG files on the phone.

## What was tested

This preview uses the same Rust digitizer as the desktop app. The Android 15 emulator test covered picking a picture, reopening a project, recovering an edit and writing to removable virtual storage. The Blue Garden JEF matched the desktop export except for the timestamp. **A physical phone, USB OTG adapter and MC350E stitch-out still need testing.**

The app requests no internet or whole-library permission. Android controls access to the selected photo and folder. The app can keep a private recovery copy. Your chosen file provider may sync saved files.

[Machine details](../MACHINE.md) · [Build and test](BUILD.md) · [Report a problem](https://github.com/FBruunA/LaGnome/issues/new)

LaGnome is an independent project. When reporting an issue, include the phone model, Android version and the step that failed. Leave personal photos and drive identifiers out of public reports.
