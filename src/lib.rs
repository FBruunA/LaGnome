pub mod bridge;
pub mod catalogue;
pub mod digitize;
pub mod document;
pub mod fabric;
pub mod jef;
pub mod model;
mod sheet;
pub mod studio;

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
pub fn embedded_html() -> String {
    let csp = r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'">"#;
    let host = r#"<script>
    document.addEventListener('keydown', (event) => {
        if (event.metaKey && ['q','w'].includes(event.key.toLowerCase())) {
            event.preventDefault();
            window.ipc.postMessage(JSON.stringify({type:'close'}));
        }
    });
    </script>"#;
    let book = include_str!("../ui/guide.html")
        .split_once("<!-- guide-start -->")
        .unwrap()
        .1
        .split_once("<!-- guide-end -->")
        .unwrap()
        .0;
    let fabric = include_str!("../ui/fabric.js").replace(
        "SAMPLE_FABRIC_JPEG",
        &B64.encode(include_bytes!("../ui/sweatshirt.jpg")),
    );
    let controller =
        include_str!("../ui/app.js").replace("/* insert-fabric-controller */", &fabric);
    include_str!("../ui/index.html")
        .replace(
            "</body>",
            &format!(
                r#"<dialog id="manual" aria-label="Janome 350E field guide">{book}</dialog></body>"#
            ),
        )
        .replace(
            "gnome.png",
            &format!(
                "data:image/png;base64,{}",
                B64.encode(include_bytes!("../ui/gnome.png"))
            ),
        )
        .replace("<head>", &format!("<head>{csp}"))
        .replace(
            r#"<link rel="stylesheet" href="style.css">"#,
            &format!(
                "<style>{}\n{}</style>",
                include_str!("../ui/style.css"),
                include_str!("../ui/fabric.css")
            ),
        )
        .replace(
            r#"<script src="app.js"></script>"#,
            &format!(
                "{}{host}<script>{controller}</script>",
                include_str!("../ui/fabric.html")
            ),
        )
}
