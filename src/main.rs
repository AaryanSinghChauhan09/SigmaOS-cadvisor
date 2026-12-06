//! SigmaOS-cadvisor — runbook/plan executor CLI.
//!
//! Commands:
//!   validate <file>   Check a plan file (one step per line)
//!   run <file>        Execute each step via `sh -c`, fail-fast
//!   list <file>       Print the plan steps
//!
//! Blank lines and `#` comments are ignored. Use `-` for stdin.

use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use sigmaos_cadvisor::Plan;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("cadvisor: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: cadvisor <command> <file>\n\
         \n\
         commands:\n\
         \x20 validate <file>\n\
         \x20 run <file>\n\
         \x20 list <file>\n\
         \n\
         <file> may be `-` for stdin"
    );
    std::process::exit(2);
}

fn load_plan(path: &str) -> Result<Plan, String> {
    let text = if path == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("cannot read stdin: {e}"))?;
        buf
    } else {
        std::fs::read_to_string(Path::new(path)).map_err(|e| format!("cannot read {path}: {e}"))?
    };
    let mut plan = Plan::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        plan.add_step(line)
            .map_err(|e| format!("line {}: {e}", n + 1))?;
    }
    Ok(plan)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        usage();
    }
    let plan = match load_plan(&args[1]) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    match args[0].as_str() {
        "validate" => match plan.validate() {
            Ok(()) => {
                println!("ok: {} step(s)", plan.len());
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "list" => {
            for (i, step) in plan_steps(&plan).iter().enumerate() {
                println!("{}: {}", i + 1, step);
            }
            ExitCode::SUCCESS
        }
        "run" => {
            let done = plan.run(|step| {
                let status = std::process::Command::new("sh")
                    .arg("-c")
                    .arg(step)
                    .status()
                    .map_err(|e| e.to_string())?;
                if status.success() {
                    Ok(())
                } else {
                    Err(format!("exit status {status}"))
                }
            });
            match done {
                Ok(steps) => {
                    println!("completed {} step(s)", steps.len());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}

/// `Plan` does not expose its steps directly; a no-op `run` returns the
/// completed step names in order, which doubles as a step listing.
fn plan_steps(plan: &Plan) -> Vec<String> {
    plan.run(|_| Ok(())).unwrap_or_default()
}
