use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{Result, anyhow};
use asar::{AsarReader, AsarWriter};
use rfd::FileDialog;
use walkdir::WalkDir;

fn main() -> Result<()> {
    let patch_dir = Path::new("patch");
    if !patch_dir.exists() {
        return Err(anyhow!("Patch directory not found"));
    }

    let mut patch_files: HashSet<PathBuf> = HashSet::new();
    for entry in WalkDir::new(patch_dir) {
        let entry = entry?;
        if entry.path().is_file() {
            patch_files.insert(entry.path().strip_prefix(patch_dir)?.to_owned());
        }
    }

    let args: Vec<String> = env::args().collect();
    let asar_path = if args.len() >= 1 {
        Some(PathBuf::from(&args[1]))
    } else {
        println!("Please select the app.asar file");
        let mut dialog = FileDialog::new()
            .set_title("Select app.asar")
            .add_filter("asar", &["asar"]);
        if let Ok(pwd) = env::current_dir() {
            dialog = dialog.set_directory(pwd);
        }

        dialog.pick_file()
    };

    if let Some(asar_path) = asar_path {
        let asar_bytes = fs::read(&asar_path)?;
        let asar_original = AsarReader::new(&asar_bytes, None)?;

        let mut asar_patched = AsarWriter::new();
        for (path, file) in asar_original.files().iter() {
            if patch_files.remove(path) {
                println!("REPLACING {}", path.display());
                asar_patched.write_file(path, fs::read(patch_dir.join(path))?, false)?;
            } else {
                asar_patched.write_file(path, file.data(), false)?;
            }
        }

        for path_extra in patch_files.iter() {
            println!("ADDING {}", path_extra.display());
            asar_patched.write_file(path_extra, fs::read(patch_dir.join(path_extra))?, false)?;
        }

        asar_patched.finalize(fs::File::create(&asar_path)?)?;
        println!("File successfully replaced");
    }

    Ok(())
}
