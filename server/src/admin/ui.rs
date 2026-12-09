//! Giao dien tinh cua dashboard quan tri (M2): 17 man cua thiet ke v3a, phuc vu tu cong admin 8788, KHONG tu 8787.
//!
//! Tai nguyen nhung vao file chay bang `include_bytes!` (khong doc dia luc chay, khong co duong dan nguoi dung de duyet thu muc).
//! Tra cuu bang bang tra chinh xac, nen khong co chuyen `..` thoat thu muc.
use super::server::{AdminRequest, AdminResponse};

pub struct Asset {
    pub path: &'static str,
    pub mime: &'static str,
    pub bytes: &'static [u8],
}

/// Tien to URL cua giao dien. Duong dan API nam duoi `/admin/api/v1`, khong thuoc bang nay.
pub const UI_PREFIX: &str = "/admin";

pub static ASSETS: &[Asset] = &[
    Asset { path: "core.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/core.js") },
    Asset { path: "data.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/data.js") },
    Asset { path: "fonts.css", mime: "text/css; charset=utf-8", bytes: include_bytes!("../../admin-ui/fonts.css") },
    Asset { path: "fonts/IBMPlexMono-400-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-400-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexMono-400-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-400-latin.woff2") },
    Asset { path: "fonts/IBMPlexMono-400-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-400-vietnamese.woff2") },
    Asset { path: "fonts/IBMPlexMono-500-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-500-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexMono-500-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-500-latin.woff2") },
    Asset { path: "fonts/IBMPlexMono-500-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-500-vietnamese.woff2") },
    Asset { path: "fonts/IBMPlexMono-600-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-600-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexMono-600-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-600-latin.woff2") },
    Asset { path: "fonts/IBMPlexMono-600-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexMono-600-vietnamese.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-400-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-400-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-400-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-400-latin.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-400-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-400-vietnamese.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-500-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-500-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-500-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-500-latin.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-500-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-500-vietnamese.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-600-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-600-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-600-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-600-latin.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-600-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-600-vietnamese.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-700-latin-ext.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-700-latin-ext.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-700-latin.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-700-latin.woff2") },
    Asset { path: "fonts/IBMPlexSansCondensed-700-vietnamese.woff2", mime: "font/woff2", bytes: include_bytes!("../../admin-ui/fonts/IBMPlexSansCondensed-700-vietnamese.woff2") },
    Asset { path: "index.html", mime: "text/html; charset=utf-8", bytes: include_bytes!("../../admin-ui/index.html") },
    Asset { path: "live.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/live.js") },
    Asset { path: "render.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/render.js") },
    Asset { path: "screens-a.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/screens-a.js") },
    Asset { path: "screens-b.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/screens-b.js") },
    Asset { path: "screens-c.js", mime: "text/javascript; charset=utf-8", bytes: include_bytes!("../../admin-ui/screens-c.js") },
    Asset { path: "style.css", mime: "text/css; charset=utf-8", bytes: include_bytes!("../../admin-ui/style.css") },
];

/// CSP cua giao dien: nhu cac phan hoi khac, cong them `style-src 'unsafe-inline'` vi thiet ke v3a dung `style=` truc tiep o vai noi.
/// Van khong cho script dong, khong cho tai tu ben ngoai.
pub const UI_CSP: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'";

/// Tra giao dien neu `req.path` la trang `/admin/...` khong thuoc API. `None` = khong phai giao dien (de nhanh API xu ly).
pub fn serve(req: &AdminRequest) -> Option<AdminResponse> {
    let rel = req.path.strip_prefix(UI_PREFIX)?;
    if rel.starts_with("/api/") || rel == "/api" {
        return None;
    }
    if rel.is_empty() {
        return Some(AdminResponse::redirect("/admin/"));
    }
    let rel = rel.strip_prefix('/')?;
    let key = if rel.is_empty() { "index.html" } else { rel };
    let asset = ASSETS.iter().find(|a| a.path == key)?;
    if !matches!(req.method.as_str(), "GET" | "HEAD") {
        return Some(AdminResponse::json(405, serde_json::json!({"error": "method_not_allowed", "message": "chi doc"})));
    }
    Some(AdminResponse { status: 200, content_type: asset.mime, headers: vec![], body: String::new(), static_body: Some(asset.bytes), ui: true })
}
