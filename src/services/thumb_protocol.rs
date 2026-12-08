use std::fs;

pub fn load_thumbnail(
    path: &str,
) -> Vec<u8> {

    fs::read(path)
        .unwrap_or_default()
}

pub fn mime_type(
    path: &str,
) -> &'static str {

    if path.ends_with(".webp") {
        "image/webp"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    }
}