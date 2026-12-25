# <img src="ui/gnome.png" width="49" alt=""> LaGnome

Turn a picture into a **Janome Memory Craft 350E** embroidery design on Windows, Mac or Android. LaGnome traces the shapes, suggests thread colors and shows you every stitch before you export a JEF file. Your artwork stays on your device.

**[Windows x64 ↓](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/LaGnome-Windows-x64.zip)** &nbsp; · &nbsp; **[Mac · Apple silicon and Intel ↓](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/LaGnome-macOS-Universal.zip)** &nbsp; · &nbsp; **[First project](docs/first-project.md)** &nbsp; · &nbsp; **[Print the quick start ↓](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/LaGnome-Quick-Start.pdf)**

**[Android preview · Download APK ↓](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/LaGnome-Android-arm64.apk)** &nbsp; · &nbsp; **[Phone and USB guide](android/README.md)** &nbsp; · &nbsp; Android 10 or later, 64-bit ARM. Pick a picture from Gallery and send the finished JEF to a connected drive. Physical USB and machine testing are still pending.

Both desktop ZIPs include a practice design and guides. Extract the whole ZIP first. On Windows, keep the files together and run **LaGnome.exe**. On a Mac, open **LaGnome.app**. The green GitHub **Code** button downloads the source files.

> **Preview release · [v0.6.0-preview.1](https://github.com/FBruunA/LaGnome/releases/tag/v0.6.0-preview.1)**
> Windows is unsigned. The Mac app is ad hoc signed and has not been notarized. Your operating system may block the app. A physical MC350E stitch-out, an Intel Mac launch and a Windows launch still need verification. Check the hoop with the machine’s **Trace** key and test on stabilized scrap first.

![Blue Garden in LaGnome. All eight blue petals share a Wave fill. The lighter petals, leaves and centers have their own patterns.](docs/images/blue-garden.png)

## Keep designs in the Catalogue

![Stitched thumbnails, threads and sizes for four example designs in the Catalogue](docs/images/catalogue.png)

Open **Catalogue** in the desktop toolbar or **Files → Catalogue** on Android. Choose **Save current** to name a version with your latest edits, or **Import projects** to add existing `.loom` files. Select a thumbnail to pick up where you left off.

**Auto-add** is on by default. When you save a project or successfully export or transfer a JEF, LaGnome keeps an editable copy in this device’s offline catalogue. Use **Save project** for a separate backup.

[Find designs and keep different versions](docs/first-project.md#save-and-reopen-a-design) · [Use the Catalogue on Android](android/README.md#keep-designs-on-your-phone)

## Choose what sews

Open **Trace → Simplify trace** to compare the area count before and after cleanup. Choose a shape or color to **Keep**, **Skip**, **Keep only** or **Change color**. Use **Background → Keep** if the app removed a part you wanted. Turn on **Black outline** for the selection or for the whole design in **Setup**.

[Follow the illustrated project guide](docs/first-project.md#clean-up-a-trace) · [Try it on your phone](android/README.md#clean-up-a-trace)

Older projects keep their trace. Save a copy before choosing **Retrace with improved colors**. Use LaGnome 0.5 or later to open projects with new tracing or area edits.

## Try it with the blue petals

1. Choose **Open** and select **Blue-Garden.loom** from the extracted folder. You can also [download the example separately](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/Blue-Garden.loom).
2. In **Zones**, click **Blue**. The number **8** tells you that all eight petals of the middle flower are selected.
3. Choose **Zigzag**, then **Preview stitches**. Only the eight selected petals change. **Undo** brings back Wave.

The original example has **6,069 stitches, six spools and five stops**. Open **Threads** to see the order. The first spool goes on before sewing, so six colors need five changes.

## Make your own

| If you want to… | Start here |
| --- | --- |
| Turn a logo into stitches | **Open** a clean PNG or SVG. Pick the hoop in **Setup**, then try **Bold logo**. |
| Use one thread and keep the details | Enable **Single thread**. Switch it off to restore your multicolor setup. |
| Use the same fill on several colors | In **Zones**, turn on **Select multiple**, choose the swatches and pick a pattern. |
| Change a pattern and keep the density | Choose a fill such as **Wave**. Your fabric profile still controls the other settings. |
| See all eight fills | Click **? → Pattern sampler**. Save any current work first. |
| Send a design to the 350E | **Save project** keeps a working copy. **Export JEF** makes the machine file. Follow the [USB steps](docs/first-project.md#take-the-design-to-the-350e). |

## Guides and support

- **[First project](docs/first-project.md)** walks you through installation, the example, your own image and common problems.
- **[Printable quick start](docs/LaGnome-Quick-Start.pdf)** gives you two pages to keep next to the machine.
- **[Offline 350E guide](https://github.com/FBruunA/LaGnome/releases/download/v0.6.0-preview.1/LaGnome-350E-Guide.html)** opens in a browser after downloading. The same searchable guide is in the app under **Janome 350E guide** or **F1**.
- **[Machine notes](MACHINE.md)** cover hoop dimensions, file limits, experimental same-thread pauses and Janome’s instructions.
- **[Report a problem](https://github.com/FBruunA/LaGnome/issues/new)** with the app version, operating system, hoop, steps and expected result. The issue tracker is public. Leave out personal artwork and identifying details.

## For developers

LaGnome uses Rust for tracing, stitch planning and JEF export. The desktop interface runs in a native webview. See [Android builds and tests](android/BUILD.md) for the phone app.

[Build and test](REFERENCE.md#native-builds) · [Formats and settings](REFERENCE.md) · [Validation report](AUDIT.md) · [Third-party notices](THIRD-PARTY-NOTICES.txt)

LaGnome is an independent project with no affiliation with Janome.
