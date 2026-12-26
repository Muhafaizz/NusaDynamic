#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod files;
#[cfg(windows)]
mod host;
mod model;
#[cfg(windows)]
mod native;
mod qa;
mod ui;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let smoke = args.iter().any(|a| a == "--smoke");
    let result = if smoke {
        qa::run(args.iter().any(|a| a == "--record"))
    } else {
        #[cfg(windows)]
        {
            host::run(args.iter().any(|a| a == "--host-check"))
        }
        #[cfg(not(windows))]
        {
            Err(anyhow::anyhow!("Jalankan di Windows atau gunakan --smoke"))
        }
    };
    if let Err(e) = result {
        if smoke {
            let _ = std::fs::write("smoke-failure.txt", format!("{e:?}"));
        } else {
            #[cfg(windows)]
            native::alert(&e.to_string());
        }
        eprintln!("{e:?}");
        std::process::exit(1)
    }
}
