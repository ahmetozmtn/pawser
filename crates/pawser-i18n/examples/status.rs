use pawser_i18n::{FluentArgs, Localizer};

fn main() {
    let preference = std::env::args().nth(1).unwrap_or_else(|| "system".into());
    let messages = Localizer::new(&preference);
    let mut args = FluentArgs::new();
    args.set("pet", "Mochi");
    println!("{}", messages.message("status-running", Some(&args)));
}
