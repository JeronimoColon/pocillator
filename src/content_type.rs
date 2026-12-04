// SPDX-License-Identifier: MIT OR Apache-2.0
//! The type of a file from a folder, based on the end of its name, such as `.html`. This code uses
//! nothing else.

/// The type for a file whose ending we don't know. It just means "some bytes", without saying what
/// they are.
const UNKNOWN: &str = "application/octet-stream";

/// The type of the file named `name`, based on the end of its name, ignoring upper and lower case.
pub(crate) fn content_type_of(name: &str) -> &'static str {
    let Some((_start, ending)) = name.rsplit_once('.') else {
        return UNKNOWN;
    };
    match ending.to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "xml" => "application/xml",
        "pdf" => "application/pdf",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/vnd.microsoft.icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        _ => UNKNOWN,
    }
}
