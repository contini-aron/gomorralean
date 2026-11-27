use std::{env, fs, process::ExitCode};

use gomorralean::{traduci, Verso};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (verso, path) = match args.as_slice() {
        [p] => (Verso::ALean, p),
        [flag, p] if flag == "--a-napule" => (Verso::ANapule, p),
        _ => {
            eprintln!("Uso: gomorralean [--a-napule] <file>");
            eprintln!("  senza flag: .glean -> Lean su stdout");
            eprintln!("  --a-napule: .lean -> napulitano su stdout");
            return ExitCode::from(2);
        }
    };
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Nun riesco a leggere {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match traduci(&src, verso) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
