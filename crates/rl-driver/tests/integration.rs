use std::path::Path;

fn run_rl(source: &str) -> String {
	let dir = tempfile::tempdir().unwrap();
	rl_driver::compile_and_run(source, dir.path()).unwrap()
}

fn run_rl_file(name: &str) -> String {
	let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent().unwrap()
		.parent().unwrap()
		.join("tests/fixtures");
	let source = std::fs::read_to_string(fixtures.join(name)).unwrap();
	run_rl(&source)
}

#[test]
fn test_hello_world() {
	assert_eq!(run_rl_file("hello.rl").trim(), "Hello");
}

#[test]
fn test_fibonacci() {
	assert_eq!(run_rl_file("fib.rl").trim(), "55");
}

#[test]
fn test_variables() {
	assert_eq!(run_rl_file("variables.rl").trim(), "50");
}

#[test]
fn test_struct_distance() {
	assert_eq!(run_rl_file("struct.rl").trim(), "5.0");
}

#[test]
fn test_enum_match() {
	let out = run_rl_file("enum.rl");
	let lines: Vec<&str> = out.trim().lines().collect();
	assert_eq!(lines[0], "78.5");
	assert_eq!(lines[1], "12.0");
}

#[test]
fn test_loop_sum() {
	assert_eq!(run_rl_file("loop.rl").trim(), "55");
}

#[test]
fn test_list() {
	assert_eq!(run_rl_file("list.rl").trim(), "[1, 2, 3, 4, 5]");
}

#[test]
fn test_inline_if_else() {
	let out = run_rl(r#"fn main(){x=10;r=if x>5{"big"}el{"small"};pr(r)}"#);
	assert_eq!(out.trim(), "\"big\"");
}

#[test]
fn test_nested_fn_calls() {
	let out = run_rl("fn add(a:int,b:int)->int{a+b}\nfn main(){pr(add(add(1,2),add(3,4)))}");
	assert_eq!(out.trim(), "10");
}

#[test]
fn test_bool_logic() {
	let out = run_rl("fn main(){a=T;b=F;pr(a&&b);pr(a||b)}");
	let lines: Vec<&str> = out.trim().lines().collect();
	assert_eq!(lines[0], "false");
	assert_eq!(lines[1], "true");
}

#[test]
fn test_loop_with_break_value() {
	let out = run_rl("fn main(){r=lp{br 42};pr(r)}");
	assert_eq!(out.trim(), "42");
}

#[test]
fn test_string_literal() {
	let out = run_rl(r#"fn main(){pr("hello world")}"#);
	assert_eq!(out.trim(), "hello world");
}

#[test]
fn test_negative_numbers() {
	let out = run_rl("fn main(){x=-5;pr(x)}");
	assert_eq!(out.trim(), "-5");
}

#[test]
fn test_modulo() {
	let out = run_rl("fn main(){pr(17%5)}");
	assert_eq!(out.trim(), "2");
}

#[test]
fn test_multiple_functions() {
	let out = run_rl("fn sqr(x:int)->int{x*x}\nfn cube(x:int)->int{x*sqr(x)}\nfn main(){pr(cube(3))}");
	assert_eq!(out.trim(), "27");
}

#[test]
fn test_closure_map() {
	let out = run_rl_file("closure.rl");
	assert_eq!(out.trim(), "[1, 4, 9, 16, 25]");
}

#[test]
fn test_trait_impl() {
	let out = run_rl_file("trait.rl");
	assert_eq!(out.trim(), "\"Pt\"");
}
