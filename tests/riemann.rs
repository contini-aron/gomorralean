//! Ogni `X.lean` di `examples/riemann-hypothesis` ha il suo `X.glean`:
//! le traduzioni devono coincidere e il giro completo non deve cambiare nulla.

use std::{fs, path::Path};

use gomorralean::{traduci, Verso};

fn raccogli(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            raccogli(&p, out);
        } else if p.extension().is_some_and(|x| x == "lean") {
            out.push(p);
        }
    }
}

#[test]
fn riemann_hypothesis_va_e_torna() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/riemann-hypothesis");
    let mut files = Vec::new();
    raccogli(&base, &mut files);
    assert_eq!(files.len(), 805);

    let mut guai = Vec::new();
    for lean_path in &files {
        let lean = fs::read_to_string(lean_path).unwrap();
        let glean = fs::read_to_string(lean_path.with_extension("glean")).unwrap();
        let nome = lean_path.strip_prefix(&base).unwrap().display();
        match traduci(&lean, Verso::ANapule) {
            Ok(g) if g == glean => {}
            Ok(_) => guai.push(format!("{nome}: lean -> glean diverso dal .glean")),
            Err(e) => guai.push(format!("{nome}: lean -> glean: {e}")),
        }
        match traduci(&glean, Verso::ALean) {
            Ok(l) if l == lean => {}
            Ok(_) => guai.push(format!("{nome}: glean -> lean diverso dal .lean")),
            Err(e) => guai.push(format!("{nome}: glean -> lean: {e}")),
        }
    }
    assert!(guai.is_empty(), "{} guai:\n{}", guai.len(), guai.join("\n"));
}
