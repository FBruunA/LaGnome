# <img src="ui/gnome.png" width="54" alt=""> LaGnome

Turn a picture into embroidery for the **Janome Memory Craft 350E**. LaGnome traces your artwork, plans the stitch path and adds a stop for each thread change. You can edit one petal or every blue area, check the result on your own shirt and save a JEF for the machine. Everything runs on your device.

**LaGnome 1.0.0** &nbsp; · &nbsp; [Release notes](https://github.com/FBruunA/LaGnome/releases/tag/v1.0.0) &nbsp; · &nbsp; [First project](docs/first-project.md) &nbsp; · &nbsp; [Printable quick start](docs/LaGnome-Quick-Start.pdf) &nbsp; · &nbsp; [Android guide](android/README.md)

| Download | Getting started |
| --- | --- |
| [**Windows x64**](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Windows-x64.zip) | Extract the whole ZIP. Run **LaGnome.exe** with **WebView2Loader.dll** beside it. |
| [**Mac · Apple silicon and Intel**](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-macOS-Universal.zip) | Extract the ZIP and open **LaGnome.app**. Requires macOS 12.3 or later. |
| [**Android · ARM64**](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Android-arm64.apk) | Open the APK on an Android 10 or later phone or tablet. See [installation and USB transfer](android/README.md). |
| [**Five practice projects**](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Starter.loombook) | Choose **Catalogue → Import** on desktop or **Saved → Import** on Android. Both desktop ZIPs include this collection. |

> Windows is unsigned. The Mac app is ad hoc signed and unnotarized. Your operating system may block it. Keep system protections enabled. [Check download hashes](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/SHA256SUMS.txt) or [build from source](REFERENCE.md#native-builds).

![Northern Lights on the hoop. The canvas picker previews the stitched design and thread colors on a different fabric.](docs/images/canvas.png)

## Start with one change

Open [**Blue-Garden.loom**](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/Blue-Garden.loom) from the extracted folder or choose **Blue Garden** from the practice collection. On Android it opens on a fresh install.

1. Choose **Zones → Blue** to select all eight blue petals. On a phone you can also tap **Try a fill** on the sample.
2. Pick **Zigzag**, then **Done** to return to the preview. Only the center flower changes.
3. Choose **Undo** to get Wave back. The stitch count goes from **5,708** back to **6,069**. Open **Run sheet** to see six spools and five stops.

![Blue Garden with all eight blue petals selected. The leaves and side flowers use their own patterns.](docs/images/blue-garden.png)

## Make it yours

| What you want to do | Where to start |
| --- | --- |
| Use a logo or illustration | **Open** a PNG, JPEG, SVG or [another supported format](REFERENCE.md#input-and-project-limits). On Android choose **Gallery** or **Files**. |
| Clean up the background | In **Trace**, compare **Original** with the shapes. Use **Simplify trace** to reduce fragments. **Keep**, **Skip** and **Keep only** let you refine the result. |
| Sew one color or change a few areas | **Single thread** keeps the separate shapes. In a multicolor design, select an area or color and choose **Change color**. Add a **Black outline** to a selection or the full design. |
| Keep density while changing a fill | Choose a profile such as **Bold logo**, then try **Wave**. Use **Pattern size** to adjust the repeat in supported fills. **Zones** lets you make local exceptions. |
| Compare the twelve fills | Open **Pattern sampler** under **?** on desktop or **Files → Sample designs** on Android. Try Grain, Herringbone, Lattice and Steps. |
| Check thread contrast | Choose **Canvas** for plain, cotton, linen, denim, knit or toweling. Pick a swatch, enter a hex color or mix one. Your device remembers the last applied canvas. The stitch settings stay the same. |

## See it on a shirt

![LaGnome's Try on fabric workspace showing Blue Garden on the sample sweatshirt](docs/images/try-on-fabric.png)

Open **Try on fabric** when you want a mockup. Start with the sample, choose a garment photo or use the camera on Android. Drag the design into place, adjust the angle and try different thread finishes. For a closer size estimate, include a ruler in the photo and choose **Match a known size**.

**Save mockup PNG** creates a picture. The preview uses the planned stitch paths. Photo placement leaves the project dimensions and JEF unchanged. Closing the preview clears the garment photo from the editor.

## Keep editable designs

**Catalogue** on desktop and **Saved** on Android hold local copies with the artwork and stitch settings. Use **Save current** to name a version or star a favorite. With **Auto-add** on, saving a project or successfully exporting a JEF keeps an editable copy here.

![Local catalogue with previews, thread colors, sizes and favorites](docs/images/catalogue.png)

- **Save project** keeps a separate `.loom` file. A temporary draft can recover unsaved edits after an interruption.
- **Back up** saves the entire collection, favorites or filtered results to one `.loombook`. Choose **Import** on another device to restore the projects. The backup includes your artwork. Store it privately outside the app.
- Old projects retain their original tracing method. Save a copy before retracing. Use **1.0 or later** on every device that edits new version 4 projects.

## Sew a test first

Choose your hoop, review **Design checks** and use **Export JEF**. Only the `.JEF` file goes to the 350E. Confirm hoop clearance with the machine’s **Trace** function and sew on stabilized scrap before using the final cloth.

A physical 350E stitch-out, an actual USB transfer from a phone, and launches on Windows and Intel Macs still need verification. Extra pauses that keep the same thread are experimental. See the [validation report](AUDIT.md).

- [Walk through your first project](docs/first-project.md) or [download the printable steps](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Quick-Start.pdf).
- Open the searchable **350E guide** in the app, press **F1** on desktop, or download the [machine guide](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-350E-Guide.html) and [phone guide](https://github.com/FBruunA/LaGnome/releases/download/v1.0.0/LaGnome-Android-Guide.html) for offline use.
- Check the [hoop, stitch limits and Janome references](MACHINE.md) or [report an issue](https://github.com/FBruunA/LaGnome/issues/new). Leave personal artwork and identifying details out of public reports.

## For developers

The Rust engine handles tracing, stitch planning, JEF export and the catalogue. The desktop apps use a native webview. Android shares the engine through JNI.

[Technical reference](REFERENCE.md) · [Build desktop](REFERENCE.md#native-builds) · [Build Android](android/BUILD.md) · [Test instructions](REFERENCE.md#reproduce-the-checks) · [Artwork](docs/design-assets.md) · [Third-party notices](THIRD-PARTY-NOTICES.txt)

LaGnome is an independent project with no affiliation with Janome.
