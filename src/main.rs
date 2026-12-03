#[cfg(feature = "cli")]
fn main() -> fb2_clean::Result<()> {
    use clap::Parser;
    use fb2_clean::{Config, Msg, cli::CliLogger};

    Msg::set_lang_from_system_locale();
    let mut cfg = Config::parse();
    cfg.output.create_dirs()?;

    CliLogger::init();
    let res = cfg.run();
    cfg.output.remove_created_dirs();
    res
}
