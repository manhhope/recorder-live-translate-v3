//! Cong cu thu tay: `cargo run -p rlt-docs --example dump -- <tep>` in markdown va canh bao.
fn main() {
    let path = std::env::args().nth(1).expect("usage: dump <file>");
    let bytes = std::fs::read(&path).expect("read file");
    match rlt_docs::convert(&bytes, &path, &rlt_docs::Limits::default()) {
        Ok(c) => {
            println!(
                "format={:?} pages={:?} warnings={:?} v={}",
                c.format,
                c.page_count,
                c.warnings.iter().map(|w| w.code()).collect::<Vec<_>>(),
                c.converter_version
            );
            println!("-----\n{}\n-----", c.markdown);
        }
        Err(e) => println!("ERROR {}: {e}", e.code()),
    }
}
