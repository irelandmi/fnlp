use std::path::{Path, PathBuf};
use std::process::Command;

pub struct CompileResult {
	pub rust_source: String,
	pub rust_path: PathBuf,
	pub binary_path: PathBuf,
}

pub fn compile(source: &str, output_dir: &Path) -> Result<CompileResult, String> {
	let tokens = rl_lexer::lex(source)?;
	let program = rl_parser::parser::parse(tokens)?;
	let rust_source = rl_codegen::emit::emit(&program);

	let rust_path = output_dir.join("output.rs");
	std::fs::write(&rust_path, &rust_source)
		.map_err(|e| format!("failed to write Rust source: {}", e))?;

	let binary_path = output_dir.join("output");
	let result = Command::new("rustc")
		.arg(&rust_path)
		.arg("-o")
		.arg(&binary_path)
		.arg("--edition")
		.arg("2021")
		.output()
		.map_err(|e| format!("failed to run rustc: {}", e))?;

	if !result.status.success() {
		let stderr = String::from_utf8_lossy(&result.stderr);
		return Err(format!("rustc compilation failed:\n{}\n\nGenerated Rust:\n{}", stderr, rust_source));
	}

	Ok(CompileResult { rust_source, rust_path, binary_path })
}

pub fn compile_and_run(source: &str, output_dir: &Path) -> Result<String, String> {
	let result = compile(source, output_dir)?;
	let output = Command::new(&result.binary_path)
		.output()
		.map_err(|e| format!("failed to run binary: {}", e))?;

	if !output.status.success() {
		let stderr = String::from_utf8_lossy(&output.stderr);
		return Err(format!("runtime error: {}", stderr));
	}

	Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn emit_rust(source: &str) -> Result<String, String> {
	let tokens = rl_lexer::lex(source)?;
	let program = rl_parser::parser::parse(tokens)?;
	Ok(rl_codegen::emit::emit(&program))
}
