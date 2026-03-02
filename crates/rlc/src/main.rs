use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "rlc", about = "r-lang compiler — compiles .rl to native binaries via Rust")]
struct Cli {
	/// Input .rl file
	file: PathBuf,

	/// Output binary path (default: input stem)
	#[arg(short, long)]
	output: Option<PathBuf>,

	/// Emit Rust source only (don't compile)
	#[arg(long)]
	emit_rust: bool,
}

fn main() {
	let cli = Cli::parse();
	let source = std::fs::read_to_string(&cli.file).unwrap_or_else(|e| {
		eprintln!("error: cannot read {}: {}", cli.file.display(), e);
		std::process::exit(1);
	});

	if cli.emit_rust {
		match rl_driver::emit_rust(&source) {
			Ok(rust) => print!("{}", rust),
			Err(e) => {
				eprintln!("error: {}", e);
				std::process::exit(1);
			}
		}
		return;
	}

	let output_dir = cli.output
		.as_ref()
		.and_then(|p| p.parent().map(|p| p.to_path_buf()))
		.unwrap_or_else(|| std::env::temp_dir().join("rlc"));

	std::fs::create_dir_all(&output_dir).unwrap_or_else(|e| {
		eprintln!("error: cannot create output dir: {}", e);
		std::process::exit(1);
	});

	match rl_driver::compile(&source, &output_dir) {
		Ok(result) => {
			if let Some(out) = &cli.output {
				std::fs::copy(&result.binary_path, out).unwrap_or_else(|e| {
					eprintln!("error: cannot copy binary: {}", e);
					std::process::exit(1);
				});
				println!("compiled: {}", out.display());
			} else {
				let stem = cli.file.file_stem().unwrap().to_string_lossy();
				let dest = cli.file.parent().unwrap_or(std::path::Path::new(".")).join(stem.as_ref());
				std::fs::copy(&result.binary_path, &dest).unwrap_or_else(|e| {
					eprintln!("error: cannot copy binary: {}", e);
					std::process::exit(1);
				});
				println!("compiled: {}", dest.display());
			}
		}
		Err(e) => {
			eprintln!("error: {}", e);
			std::process::exit(1);
		}
	}
}
