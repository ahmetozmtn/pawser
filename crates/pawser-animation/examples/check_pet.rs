use pawser_animation::{AssetError, load_m1};
use pawser_i18n::{FluentArgs, Localizer};
use std::{env, fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let root = PathBuf::from(args.next().unwrap_or_else(|| "assets/pets/mochi".into()));
    let manifest = fs::read(root.join("pet.json")).unwrap_or_default();
    let Err(error) = load_m1(&manifest, |file| fs::read(root.join(file)).ok()) else {
        return ExitCode::SUCCESS;
    };
    let localizer = Localizer::new(
        args.next()
            .as_deref()
            .and_then(|s| s.to_str())
            .unwrap_or("system"),
    );
    let mut vars = FluentArgs::new();
    let key = match error {
        AssetError::Manifest => "pet-manifest-invalid",
        AssetError::Missing(file) => {
            vars.set("file", file);
            "pet-frame-missing"
        }
        AssetError::Invalid(file) => {
            vars.set("file", file);
            "pet-frame-invalid"
        }
    };
    eprintln!("{}", localizer.message(key, Some(&vars)));
    ExitCode::FAILURE
}
