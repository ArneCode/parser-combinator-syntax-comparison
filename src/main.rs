use std::env;
use std::process::{Command, ExitCode};

const EXAMPLES: &[&str] = &[
    "dice-nom",
    "dice-chumsky",
    "dice-marser",
    "signature-nom",
    "signature-chumsky",
    "signature-marser",
];

fn usage() -> &'static str {
    "Usage: parser-combinator-syntax-comparison [EXAMPLE | list | all]\n\
     \n\
     Run parser examples and their built-in checks.\n\
     \n\
     Commands:\n\
       list              List available examples\n\
       all               Run all examples (default)\n\
       <example-name>    Run a single example (e.g. dice-nom)\n"
}

fn run_example(name: &str) -> bool {
    eprintln!("→ {name}");
    Command::new("cargo")
        .args(["run", "--example", name, "--quiet"])
        .status()
        .expect("failed to run cargo")
        .success()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let target = match args.as_slice() {
        [] => None,
        [cmd] if cmd == "all" => None,
        [cmd] if cmd == "list" => {
            for name in EXAMPLES {
                println!("{name}");
            }
            return ExitCode::SUCCESS;
        }
        [cmd] if cmd == "help" || cmd == "--help" || cmd == "-h" => {
            print!("{}", usage());
            return ExitCode::SUCCESS;
        }
        [name] => Some(name.as_str()),
        _ => {
            eprintln!("{}", usage());
            return ExitCode::from(2);
        }
    };

    let names: Vec<&str> = match target {
        Some(name) => {
            if EXAMPLES.contains(&name) {
                vec![name]
            } else {
                eprintln!("unknown example: {name}\n");
                eprint!("{}", usage());
                return ExitCode::from(2);
            }
        }
        None => EXAMPLES.to_vec(),
    };

    let mut failed = false;
    for name in names {
        if !run_example(name) {
            failed = true;
        }
    }

    if failed {
        eprintln!("some examples failed");
        ExitCode::from(1)
    } else {
        eprintln!("all examples passed");
        ExitCode::SUCCESS
    }
}
