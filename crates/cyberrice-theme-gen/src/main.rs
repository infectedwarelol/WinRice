use std::path::PathBuf;
use std::process::ExitCode;

use cyberrice_core::Palette;
use cyberrice_theme_gen::{BaseDir, generate_all};

fn run(palette_path: PathBuf, output_dir: PathBuf) -> Result<usize, String> {
    let palette = Palette::load(&palette_path).map_err(|error| error.to_string())?;
    let files = generate_all(&palette).map_err(|error| error.to_string())?;
    for file in &files {
        let base = match file.base {
            BaseDir::Config => "config",
            BaseDir::Data => "data",
            BaseDir::BrowserProfile => "browser-profile",
        };
        let target = output_dir.join(base).join(&file.relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        std::fs::write(&target, &file.contents)
            .map_err(|error| format!("{}: {error}", target.display()))?;
    }
    Ok(files.len())
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(palette_path), Some(output_dir), None) =
        (arguments.next(), arguments.next(), arguments.next())
    else {
        eprintln!("usage: cyberrice-theme-gen <palette.toml> <output-dir>");
        return ExitCode::from(2);
    };
    match run(PathBuf::from(palette_path), PathBuf::from(output_dir)) {
        Ok(count) => {
            println!("generated {count} files");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
