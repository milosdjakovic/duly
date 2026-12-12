//! The `duly` command on its own, without the desktop app (F047).

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        args.push("--help".into());
    }
    let code = duly_cli::run(args).unwrap_or_else(|| {
        duly_cli::agents::say("Unknown command. `duly --help` lists what it does.");
        2
    });
    std::process::exit(code);
}
