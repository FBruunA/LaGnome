//! Generate a printable offline field guide and the embedded interface for testing.
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("Pass the output directory"));
    let guide = include_str!("../ui/guide.html").replace(
        "gnome.png",
        &format!(
            "data:image/png;base64,{}",
            B64.encode(include_bytes!("../ui/gnome.png"))
        ),
    );
    std::fs::write(dir.join("LaGnome-350E-Guide.html"), guide).unwrap();
    std::fs::write(dir.join("embedded.html"), lagnome::embedded_html()).unwrap();
}
