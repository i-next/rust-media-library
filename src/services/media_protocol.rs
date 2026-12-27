/// Lit l'image demandée par `http://media.localhost/<chemin encodé>`.
/// Ne sert que des images : jamais un fichier quelconque du disque.
pub fn read_media_for_viewer(uri_path: &str) -> Option<(Vec<u8>, &'static str)> {
    let decoded = urlencoding::decode(uri_path.trim_start_matches('/'))
        .ok()?
        .into_owned();
    let path = std::path::Path::new(&decoded);

    let mime = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        _ => return None,
    };

    if !path.is_file() {
        return None;
    }
    std::fs::read(path).ok().map(|bytes| (bytes, mime))
}