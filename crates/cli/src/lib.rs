//! The `duly` command and its MCP server (F033, decision 0021): the app's tools for people and
//! their agents. The desktop app's binary answers it; a standalone `duly` binary comes with its release.

pub mod agents;
mod wiring;

// The core's modules, reachable as `crate::…` in the agents' code like before the split.
pub(crate) use duly_core::{
    clients, config, dashboard, export, history, invoices, model, money, records, reports,
    schedules, services, vault,
};

/// `duly <command>` and `duly mcp` (F033): run without the window and return the exit code.
/// `None`: the arguments aren't the command line's, so the app starts as usual.
pub fn command_line() -> Option<i32> {
    run(std::env::args().skip(1).collect())
}

/// Runs the command line's arguments (without the program's name); `None` if they aren't its.
pub fn run(args: Vec<String>) -> Option<i32> {
    if !agents::cli::wanted(&args) {
        return None;
    }
    let Some(dir) = agents::config_dir() else {
        agents::say("The app's settings folder can't be found.");
        return Some(1);
    };
    let today = duly_core::clock::today;
    if args[0] == "guard" {
        // A hook: whatever happens, the agent's call is never broken (exit 0).
        let mut input = String::new();
        let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input);
        let agent = args.get(1).map_or("", String::as_str);
        if let Some(out) = agents::guard::answer(agent, &input, &dir, &duly_core::clock::now()) {
            println!("{out}");
        }
        return Some(0);
    }
    if args[0] == "mcp" {
        let vault = args
            .iter()
            .position(|a| a == "--vault")
            .and_then(|i| args.get(i + 1))
            .cloned();
        agents::mcp::serve(
            std::io::stdin().lock(),
            std::io::stdout().lock(),
            &dir,
            vault.as_deref(),
            duly_core::clock::now,
            today,
        );
        return Some(0);
    }
    Some(agents::cli::run(
        &args,
        &dir,
        &mut std::io::stdout(),
        &duly_core::clock::now(),
        today(),
    ))
}
