use std::path::{Path, PathBuf};

use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short)]
    output_path: Option<PathBuf>,

    #[arg(value_name = "FILES", required = true)]
    source_files: Vec<PathBuf>,
}

fn _default_output_path(input: &Path) -> PathBuf {
    if input.extension().and_then(|ext| ext.to_str()) == Some("cl") {
        input.with_extension("s")
    } else {
        let mut output = input.to_path_buf();
        output.set_extension("s");
        output
    }
}

fn main() {
    let args = Args::parse();

    println!("{:?}", args.source_files);

    let file = args.source_files[0].as_path();

    // for input in inputs {
    //     let output = if let Some(ref override_path) = output_arg {
    //         override_path.clone()
    //     } else {
    //         default_output_path(&input)
    //     };

    //     match compiler::compile_file(&input, &output) {
    //         Ok(path) => println!("Wrote {}", path.display()),
    //         Err(error) => {
    //             eprintln!("Failed to compile {}: {}", input.display(), error);
    //             std::process::exit(1);
    //         }
    //     }
    // }
}
