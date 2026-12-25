//! Package the transparent LaGnome artwork into platform icon sizes.
use image::{
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::FilterType,
};
fn main() {
    let original = image::load_from_memory(include_bytes!("../assets/LaGnome.png")).unwrap();
    let dir = std::env::args()
        .nth(1)
        .expect("Supply the destination .iconset folder.");
    std::fs::create_dir_all(&dir).unwrap();
    let sized = |s| {
        original
            .resize_exact(s, s, FilterType::Lanczos3)
            .into_rgba8()
    };
    for size in [16, 32, 128, 256, 512] {
        for (k, suffix) in [(1, ""), (2, "@2x")] {
            sized(size * k)
                .save(format!("{dir}/icon_{size}x{size}{suffix}.png"))
                .unwrap();
        }
    }
    sized(176).save("ui/gnome.png").unwrap();
    let mut frames = vec![];
    for s in [16, 24, 32, 48, 64, 128, 256] {
        let img = sized(s);
        frames.push(IcoFrame::as_png(&img, s, s, image::ExtendedColorType::Rgba8).unwrap());
    }
    IcoEncoder::new(std::fs::File::create("assets/icon.ico").unwrap())
        .encode_images(&frames)
        .unwrap();
}
