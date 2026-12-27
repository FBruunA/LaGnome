# LaGnome for Android

Turn a picture into embroidery for the Janome Memory Craft 350E. Choose a hoop, check the thread order and send the finished JEF to a USB stick. You can try the flower design immediately, even without a drive.

**[Download LaGnome 1.0.0 for Android](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Android-arm64.apk)** · [Release and checksums](https://github.com/FBruunA/LaGnome/releases/tag/v1.0.0) · [Back up designs](#keep-designs-on-your-phone) · [USB transfer](#send-to-a-usb-stick)

<p align="center">
  <img src="images/home.png" width="31%" alt="Blue Garden on hoop A with its stitch timeline and editing tools">
  <img src="images/zones.png" width="31%" alt="Eight blue petals selected together for editing">
  <img src="images/export.png" width="31%" alt="JEF export with the design name and removable drive controls">
</p>

## Install on your phone

1. Use a phone or tablet running **Android 10 or later on 64-bit ARM** with an up-to-date Android System WebView. If you already have a LaGnome preview, keep it installed and back up your important projects before updating.
2. Open the download link on your phone and tap **LaGnome-Android-arm64.apk** in Downloads. If Android asks about installing from this source, review the source first. You can switch that permission off again afterward. Keep Play Protect enabled. See [Google’s installation guidance](https://support.google.com/android/answer/9457058).
3. Open **LaGnome**. A fresh installation starts with **Blue Garden**. If an unsaved design returns, save it before switching designs. For offline help, tap **Files → Your first design** or **Files → Janome 350E guide**.

## Try changing just the blue petals

Tap **Try a fill → Zigzag**. All eight blue petals change together. Tap **Done** to see the new **5,708** stitches. **Undo** brings back Wave and the original **6,069** stitches. Reopen this example through **Files → Sample designs → Blue Garden**.

- To choose a whole color again, tap **Zones → Blue**. To change one petal, tap its shape on the hoop. Use **Find individual areas** for tiny shapes.
- To combine colors, turn on **Select multiple**, tap the swatches and choose **Edit … areas**. Tap **Colors** to choose again.
- Tap a panel title or swipe up on it for more room. Tap **Done** to return to the design. Rotate the phone to put controls beside the hoop.

## Make your own design

1. **Pick the artwork.** Tap **Gallery** and choose one picture. Android shares the selected photo with LaGnome. If the photo picker is unavailable, Android Files opens. For SVG artwork or an existing project, tap **Files → Open from Files**. Start with simple shapes or a transparent PNG. JPEG, HEIC, WebP, AVIF, BMP, GIF and TIFF also work. Choose a single frame or page.
2. **Match the hoop.** Tap **Setup → Hoop**. Select the rectangular **A** standard field of 126 × 110 mm, **B** large at 140 × 200 mm or **C** free arm at 50 × 50 mm. Check the template supplied with your actual hoop and leave a margin.
3. **Choose a profile.** Tap **Setup → Profile**. Start with **Auto** or use the question mark for fabric advice. Under **Pattern**, tap **Patterns** to see all 12 fills. Try **Bold logo** followed by **Wave** for dense, curved rows. A pattern change keeps your profile. Where available, **Pattern size** changes the repeat from 60% to 180%.
4. **Place the design.** In **Arrange**, drag the design to move it or pull a corner to resize it. Pinch to zoom. For exact measurements or **Fit to hoop**, open **Setup → Size**. The app updates the stitch plan automatically.
5. **Choose the colors.** Each change of thread adds a stop. The first spool goes on before sewing, so the six-color sample has five changes. For one spool, turn on **Setup → Single thread**. For a solid silhouette, try **Max colors 1** with **Fill** and **Remove background**.
6. **Check the sequence.** In **Threads**, use the arrows to reorder layers or tap a spool to change its thread. Open **Run sheet** to see what to load at each stop. Tap a section to preview from its first stitch.
7. **Play the stitches.** Tap **Done → Preview** and press Play. To add an extra pause, expand the timeline with its arrow, choose a stitch inside a section and tap **Pause here**. Set these pauses last because editing the path can clear them. Same-thread pauses are experimental. Test them on scrap.

## Clean up a trace

1. **Reduce clutter first.** Tap **Trace → Simplify trace**. Compare the before and after counts. Try **Balanced** or **Bold**, or lower **Max colors** to group similar shades. Check lettering and eyes before choosing **Apply trace**. Retracing can reset area edits and pauses. For rough edges, adjust **Setup → Pattern → Trace smoothing**.
2. **Choose what sews.** Tap **Original** to compare the picture with the trace. Select individual shapes or a color. **Skip** leaves an area bare, **Keep** restores it and **Keep only** skips the other areas. Tap **Quick skip** to switch individual areas on and off. Dashed areas are skipped. **Background → Keep** restores detected paper. Transparent pixels stay empty.
3. **Correct a color.** Select the blue petals, open **Change color** and choose a spool. Clear the selection and pick one petal to give it a different thread. **Use layer color** restores its link to Threads. Turn off **Single thread** first.
4. **Add a black edge.** Turn on **Setup → Black outline** for the whole design, or select specific areas in **Trace** and turn it on there. Black sews last around the outside and holes. Check for an extra stop. Start with **Fill** to avoid doubling up existing outlines.

**Older projects keep their original trace.** Save a copy first, then choose **Trace → Retrace with improved colors** to try the updated tracing. New artwork uses project format v4. New patterns and pattern-size edits can also upgrade a project to v4. Use LaGnome 1.0 or later on every device that will edit those files.

## Check the fabric and colors

<img src="images/canvas.png" width="290" alt="Canvas fabric with texture choices, color swatches and a sample of the design threads">

Tap **Canvas** beside Preview, choose a texture and color, then tap **Apply to canvas**. Check light threads on pale linen or dark threads on denim. The picker shows your design and its estimated thread colors. Try a swatch, enter a six-digit hex value or mix a custom shade. The app remembers your choice on this device and flags threads that might blend in. Your stitch settings stay the same.

During playback tap **Show all** to return to the whole design. Export includes all planned stitches. Tap **Compare** in Preview and drag the divider to compare the original picture with the stitches. On Blue Garden, try a fill first or open **View tools → Compare with original**.

## Try on fabric

<img src="images/fabric.png" width="290" alt="A design placed on a sweatshirt with controls for the camera, gallery, placement and thread finish">

1. Tap **Try on fabric** below the hoop or inside **Export**. Try the sample sweatshirt first.
2. Choose **Camera** to take a picture with the system camera or **Gallery** for an existing photo. Lay the fabric flat and photograph it straight on in soft light.
3. Drag the embroidery to place it. Pinch to resize or adjust **Rotation**, **Tilt**, **Follow folds** and **Thread finish**. Tap **Before** to see the original photo.
4. For a closer size estimate, include a ruler on the fabric. Choose **Match a known size**, tap both ends of a measured span, enter its length in millimeters and tap **Match size**. Camera angle and folds can affect this estimate.
5. Choose **Save mockup PNG** to keep a picture. The design dimensions and JEF stay unchanged.

LaGnome processes the photo locally. The camera gets temporary access to one private file. Closing the preview clears the photo from the editor. Your camera app and the location you choose for a PNG may have their own storage or sync settings.

## Keep designs on your phone

Download the [five practice designs](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Starter.loombook), then choose **Saved → Import** and select the file. Try Northern Lights to see different patterns in the sky, mountains and water.

<img src="images/catalogue.png" width="290" alt="The Android Catalogue with saved designs, search, hoop filters and favorites">

- **Save an editable design.** Tap **Saved → Save current** and give the design a name. The catalogue stores the artwork, threads and stitch settings on this device. Tap a thumbnail to reopen it. Search by name, filter by hoop, star favorites or use **…** to rename or remove a catalogue copy.
- **Keep versions automatically.** With **Auto-add** on, saving a project or successfully exporting a JEF adds an editable copy. Changed designs keep their earlier versions. Identical saves share one entry.
- **Move one project.** Choose **Files → Save project** for an editable `.loom` file. Reopen it on Android, Windows or Mac. **Save traced SVG** keeps the shapes. **Export** creates the machine’s `.JEF` file. LaGnome cannot reopen a JEF for editing.
- **Back up the catalogue.** Tap **Saved → Back up**. Choose the entire catalogue, current results or favorites when available. Tap **Choose location** and save the `.loombook` somewhere safe outside the app. It includes artwork, names and favorites. Each backup can contain up to 5,000 designs and 512 MB. Filter large collections into smaller groups.
- **Restore on another device.** Copy the file to that device. On Android tap **Saved → Import** and select the `.loombook`. On desktop use **Catalogue → Import**. You can also import individual `.loom` projects. Existing copies stay in place.

LaGnome keeps one private draft for recovery after edits and when you switch apps. Open **Files** to check its status. If it returns on startup, choose **Save project** to keep it. If the draft cannot open, **Save unopened recovery file** lets you keep the original bytes. Clearing app data or uninstalling can erase the catalogue and draft. Keep a separate backup.

## Send to a USB stick

Use a phone that supports USB storage, an OTG adapter if needed and a compatible stick **up to 2 GB**. Janome recommends keeping **25 designs or fewer** on the stick. See [Janome’s USB guide, pages 1 and 11–12](https://www.janome.com/wp-content/uploads/2024/09/transferring-designs-to-usb-stick-or-ata-card-no-software.pdf#page=11).

1. **Prepare the stick once.** On the 350E, open a built-in design, select Edit and save it to the stick to create the folders. Wait for saving to finish before removing it. Formatting erases files.
2. **Connect it to the phone.** Wait for the drive to appear in Android Files. Tap **Export** or the USB indicator. Check the drive name and capacity, especially if your phone also has an SD card.
3. **Allow the destination.** Tap **Choose USB folder**. Open the stick and go to **Embf5 → MyDesign → Use this folder → Allow**. If the folders are missing, create **Embf5** at the top of the stick and grant access there. LaGnome can create **MyDesign** inside it. The app remembers the folder for that drive. **Forget access** removes the link.
4. **Send and verify.** Choose a name of one to eight letters or digits, such as **FLOWER**. Tap **Send to** followed by the drive name. LaGnome adds a number if the name is taken. Wait for **Transfer verified** and note the final filename. LaGnome reads the file back and compares every byte.
5. **Eject and check.** Eject the drive in Android before unplugging it. Insert it in the 350E and choose **USB memory → MyDesign → FLOWER.JEF**, using your actual filename. Confirm the attached hoop, orientation and color order. Run the machine’s **Trace** check for clearance. Test on stabilized scrap before using the final fabric. See the [350E instruction book](https://www.janome.com/wp-content/uploads/2024/09/inst-book-mc350e.pdf#page=28).

## If something goes wrong

- **Picture missing from Gallery?** Try **Files → Open from Files** or save a local PNG or JPEG copy. Crop large photos to the subject. Keep images within 60 megapixels and files within 96 MB.
- **Export unavailable?** Tap the dimensions or the check icon in Preview. Fit the design to the selected hoop, reduce colors or pauses, or use wider spacing. LaGnome allows up to 12 sections and checks the encoded 64,000-point limit including jumps.
- **Drive missing or read-only?** Check Android Files, the adapter and the phone’s OTG setting, then tap **Refresh**. If two drives share an ID, connect one at a time. You can also choose **Save JEF to Files**, then copy the JEF to `Embf5/MyDesign` using a file manager or computer.
- **Verification failed?** Leave that copy unused. Check free space, reconnect the stick and use **Change folder** to grant access again. Retry with a fresh name.
- **350E cannot find the file?** Check the folder, short filename, drive size and extension. Try the stick with a built-in design saved from the machine. Keep projects and SVG files on the phone.

## What was tested

The Android app uses the same Rust digitizer as the desktop app. Automated checks exercised the phone interface, recovery, catalogue backups, JEF creation and simulated storage failures. Screenshots may show virtual storage on an emulator. **A physical phone, USB OTG adapter and MC350E stitch-out still need testing.**

LaGnome is an independent project. The app requests no internet or whole-library permission. Android controls access to the selected photo and folder. Your chosen file provider may sync saved files.

[Machine details](../MACHINE.md) · [Build and test](BUILD.md) · [Report a problem](https://github.com/FBruunA/LaGnome/issues/new)

When reporting an issue, include the phone model, Android version and the step that failed. Leave personal photos and drive identifiers out of public reports.
