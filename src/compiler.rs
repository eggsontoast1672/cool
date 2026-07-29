use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::lexer::tokenize_source as lex;
use crate::parser::parse_tokens;

pub fn compile_file(input_path: &Path, output_path: &Path) -> io::Result<PathBuf> {
    let source = fs::read_to_string(input_path)?;
    let tokens = lex(&source).unwrap();
    let program = parse_tokens(&tokens);
    let output = format!(
        ";; Cool compiler output for {}\n;; class count: {}\n",
        input_path.display(),
        program.classes.len()
    );
    fs::write(output_path, output)?;
    Ok(output_path.to_path_buf())
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use std::io::Write;
//     use tempfile::NamedTempFile;
// 
//     #[test]
//     fn compile_file_writes_output() {
//         let mut input = NamedTempFile::new().unwrap();
//         write!(input, "class Main {{ main() : Int {{ 0 }}; }}").unwrap();
//         let output_path = input.path().with_extension("s");
// 
//         let result = compile_file(input.path(), &output_path).unwrap();
//         assert_eq!(result, output_path);
//         assert!(output_path.exists());
//     }
// }
// 