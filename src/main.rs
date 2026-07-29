use std::env;
use std::path::{Path, PathBuf};

use cool::compiler;

fn print_usage(program_name: &str) {
    eprintln!("Usage: {} [ -o fileout ] file1.cl file2.cl ... fileN.cl", program_name);
}

fn parse_args() -> Result<(Option<PathBuf>, Vec<PathBuf>), String> {
    let mut args = env::args_os().skip(1);
    let mut output = None;
    let mut files = Vec::new();

    while let Some(arg) = args.next() {
        if arg == "-o" {
            if output.is_some() {
                return Err("Output path already specified".into());
            }

            output = args.next().map(PathBuf::from);

            if output.is_none() {
                return Err("Expected filename after '-o'".into());
            }
        } else {
            files.push(PathBuf::from(arg));
        }
    }

    if files.is_empty() {
        return Err("No input files".into());
    }

    Ok((output, files))
}

fn default_output_path(input: &Path) -> PathBuf {
    if input.extension().and_then(|ext| ext.to_str()) == Some("cl") {
        input.with_extension("s")
    } else {
        let mut output = input.to_path_buf();
        output.set_extension("s");
        output
    }
}

fn main() {
    let program = env::args().next().unwrap_or_else(|| "coolc".into());
    let (output_arg, inputs) = match parse_args() {
        Ok(result) => result,
        Err(error) => {
            print_usage(&program);
            eprintln!("Error: {}", error);
            std::process::exit(1);
        }
    };

    if output_arg.is_some() && inputs.len() > 1 {
        eprintln!("Error: '-o' may only be used with a single input file.");
        std::process::exit(1);
    }

    for input in inputs {
        let output = if let Some(ref override_path) = output_arg {
            override_path.clone()
        } else {
            default_output_path(&input)
        };

        match compiler::compile_file(&input, &output) {
            Ok(path) => println!("Wrote {}", path.display()),
            Err(error) => {
                eprintln!("Failed to compile {}: {}", input.display(), error);
                std::process::exit(1);
            }
        }
    }
}
