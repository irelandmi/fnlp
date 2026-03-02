use rl_parser::ast::*;
use std::collections::HashSet;
use std::fmt::Write;

pub fn emit(program: &Program) -> String {
	let mut ctx = EmitCtx::new(program);
	ctx.emit_program(program);
	ctx.out
}

struct EmitCtx {
	out: String,
	indent: usize,
	impl_self_ty: Option<String>,
	declared: HashSet<String>,
}

impl EmitCtx {
	fn new(_program: &Program) -> Self {
		Self { out: String::new(), indent: 0, impl_self_ty: None, declared: HashSet::new() }
	}

	fn write_indent(&mut self) {
		for _ in 0..self.indent {
			self.out.push('\t');
		}
	}

	fn newline(&mut self) {
		self.out.push('\n');
	}

	fn emit_program(&mut self, program: &Program) {
		let mut need_hashmap = false;
		let mut need_hashset = false;
		for item in &program.items {
			self.scan_for_collections(item, &mut need_hashmap, &mut need_hashset);
		}
		if need_hashmap {
			self.out.push_str("use std::collections::HashMap;\n");
		}
		if need_hashset {
			self.out.push_str("use std::collections::HashSet;\n");
		}
		if need_hashmap || need_hashset {
			self.newline();
		}
		for (i, item) in program.items.iter().enumerate() {
			if i > 0 {
				self.newline();
			}
			self.emit_item(item);
		}
	}

	fn scan_for_collections(&self, item: &Item, need_hashmap: &mut bool, need_hashset: &mut bool) {
		let src = format!("{:?}", item);
		if src.contains("\"mp\"") {
			*need_hashmap = true;
		}
		if src.contains("\"st\"") && src.contains("Generic") {
			*need_hashset = true;
		}
	}

	fn emit_item(&mut self, item: &Item) {
		match item {
			Item::Fn(f) => self.emit_fn(f, false),
			Item::Struct(s) => self.emit_struct(s),
			Item::Enum(e) => self.emit_enum(e),
			Item::Trait(t) => self.emit_trait(t),
			Item::Impl(i) => self.emit_impl(i),
			Item::Use(name) => {
				self.write_indent();
				let _ = writeln!(self.out, "use {};", name);
			}
		}
	}

	fn emit_fn(&mut self, f: &FnDef, is_method: bool) {
		self.write_indent();
		let _ = write!(self.out, "fn {}(", f.name);
		let is_self_method = is_method && !f.params.is_empty() && self.is_self_param(&f.params[0]);
		for (i, p) in f.params.iter().enumerate() {
			if i > 0 {
				self.out.push_str(", ");
			}
			if i == 0 && is_self_method {
				self.out.push_str("&self");
			} else {
				self.out.push_str(&p.name);
				self.out.push_str(": ");
				if let Some(ty) = &p.ty {
					self.out.push_str(&self.emit_type(ty));
				} else {
					self.out.push_str("_");
				}
			}
		}
		self.out.push(')');
		if let Some(ret) = &f.ret {
			let _ = write!(self.out, " -> {}", self.emit_type(ret));
		}
		self.out.push_str(" {\n");
		let prev_declared = std::mem::take(&mut self.declared);
		for p in &f.params {
			self.declared.insert(p.name.clone());
		}
		self.indent += 1;
		self.emit_block_body(&f.body, true);
		self.indent -= 1;
		self.declared = prev_declared;
		self.write_indent();
		self.out.push_str("}\n");
	}

	fn is_self_param(&self, p: &Param) -> bool {
		p.name == "s" && p.ty.is_none()
	}

	fn emit_type(&self, ty: &Ty) -> String {
		match ty {
			Ty::Named(n) => self.map_type_name(n),
			Ty::Generic(n, args) => {
				let base = self.map_generic_name(n);
				let args_str: Vec<String> = args.iter().map(|a| self.emit_type(a)).collect();
				format!("{}<{}>", base, args_str.join(", "))
			}
			Ty::Unit => "()".into(),
			Ty::Tuple(tys) => {
				let inner: Vec<String> = tys.iter().map(|t| self.emit_type(t)).collect();
				format!("({})", inner.join(", "))
			}
			Ty::SelfTy => "Self".into(),
		}
	}

	fn map_type_name(&self, name: &str) -> String {
		match name {
			"int" => "i64".into(),
			"flt" => "f64".into(),
			"str" => "String".into(),
			"bl" => "bool".into(),
			"chr" => "char".into(),
			_ => name.into(),
		}
	}

	fn map_generic_name(&self, name: &str) -> String {
		match name {
			"ls" => "Vec".into(),
			"mp" => "HashMap".into(),
			"st" => "HashSet".into(),
			"opt" => "Option".into(),
			"res" => "Result".into(),
			_ => name.into(),
		}
	}

	fn emit_struct(&mut self, s: &StructDef) {
		self.write_indent();
		self.out.push_str("#[derive(Clone, Debug)]\n");
		self.write_indent();
		let _ = writeln!(self.out, "struct {} {{", s.name);
		self.indent += 1;
		for field in &s.fields {
			self.write_indent();
			let _ = writeln!(self.out, "{}: {},", field.name, self.emit_type(&field.ty));
		}
		self.indent -= 1;
		self.write_indent();
		self.out.push_str("}\n");
	}

	fn emit_enum(&mut self, e: &EnumDef) {
		self.write_indent();
		self.out.push_str("#[derive(Clone, Debug)]\n");
		self.write_indent();
		let _ = writeln!(self.out, "enum {} {{", e.name);
		self.indent += 1;
		for v in &e.variants {
			self.write_indent();
			if v.fields.is_empty() {
				let _ = writeln!(self.out, "{},", v.name);
			} else {
				let fields: Vec<String> = v.fields.iter().map(|f| self.emit_type(f)).collect();
				let _ = writeln!(self.out, "{}({}),", v.name, fields.join(", "));
			}
		}
		self.indent -= 1;
		self.write_indent();
		self.out.push_str("}\n");
	}

	fn emit_trait(&mut self, t: &TraitDef) {
		self.write_indent();
		let _ = writeln!(self.out, "trait {} {{", t.name);
		self.indent += 1;
		for m in &t.methods {
			self.write_indent();
			let _ = write!(self.out, "fn {}(", m.name);
			let is_self_method = !m.params.is_empty() && self.is_self_param(&m.params[0]);
			for (i, p) in m.params.iter().enumerate() {
				if i > 0 {
					self.out.push_str(", ");
				}
				if i == 0 && is_self_method {
					self.out.push_str("&self");
				} else {
					self.out.push_str(&p.name);
					self.out.push_str(": ");
					if let Some(ty) = &p.ty {
						self.out.push_str(&self.emit_type(ty));
					} else {
						self.out.push_str("_");
					}
				}
			}
			self.out.push(')');
			if let Some(ret) = &m.ret {
				let _ = write!(self.out, " -> {}", self.emit_type(ret));
			}
			if m.body.stmts.is_empty() {
				self.out.push_str(";\n");
			} else {
				self.out.push_str(" {\n");
				self.indent += 1;
				self.emit_block_body(&m.body, true);
				self.indent -= 1;
				self.write_indent();
				self.out.push_str("}\n");
			}
		}
		self.indent -= 1;
		self.write_indent();
		self.out.push_str("}\n");
	}

	fn emit_impl(&mut self, im: &ImplBlock) {
		self.write_indent();
		if let Some(tr) = &im.trait_name {
			let _ = writeln!(self.out, "impl {} for {} {{", tr, im.ty);
		} else {
			let _ = writeln!(self.out, "impl {} {{", im.ty);
		}
		self.impl_self_ty = Some(im.ty.clone());
		self.indent += 1;
		for m in &im.methods {
			self.emit_fn(m, true);
		}
		self.indent -= 1;
		self.impl_self_ty = None;
		self.write_indent();
		self.out.push_str("}\n");
	}

	fn emit_block_body(&mut self, block: &Block, is_fn_body: bool) {
		let len = block.stmts.len();
		for (i, stmt) in block.stmts.iter().enumerate() {
			let is_last = i == len - 1;
			match stmt {
				Stmt::Assign(name, val) => {
					self.write_indent();
					if self.declared.contains(name) {
						let _ = write!(self.out, "{} = ", name);
					} else {
						let _ = write!(self.out, "let mut {} = ", name);
						self.declared.insert(name.clone());
					}
					self.emit_expr(val);
					self.out.push_str(";\n");
				}
				Stmt::Return(val) => {
					self.write_indent();
					if let Some(v) = val {
						self.out.push_str("return ");
						self.emit_expr(v);
						self.out.push_str(";\n");
					} else {
						self.out.push_str("return;\n");
					}
				}
				Stmt::Break(val) => {
					self.write_indent();
					if let Some(v) = val {
						self.out.push_str("break ");
						self.emit_expr(v);
						self.out.push_str(";\n");
					} else {
						self.out.push_str("break;\n");
					}
				}
				Stmt::Continue => {
					self.write_indent();
					self.out.push_str("continue;\n");
				}
				Stmt::Expr(expr) => {
					self.write_indent();
					self.emit_expr(expr);
					if is_last && is_fn_body {
						self.out.push('\n');
					} else {
						self.out.push_str(";\n");
					}
				}
			}
		}
	}

	fn emit_expr(&mut self, expr: &Expr) {
		match expr {
			Expr::Int(n) => { let _ = write!(self.out, "{}", n); }
			Expr::Float(f) => {
				let s = format!("{}", f);
				if !s.contains('.') {
					let _ = write!(self.out, "{}.0", s);
				} else {
					self.out.push_str(&s);
				}
			}
			Expr::Str(s) => { let _ = write!(self.out, "\"{}\"", s); self.out.push_str(".to_string()"); }
			Expr::Char(c) => { let _ = write!(self.out, "'{}'", c); }
			Expr::Bool(b) => { self.out.push_str(if *b { "true" } else { "false" }); }
			Expr::Ident(name) => {
				if name == "()" {
					self.out.push_str("()");
				} else {
					self.out.push_str(&self.map_self_ident(name));
				}
			}
			Expr::Binary(left, op, right) => {
				self.emit_expr(left);
				let _ = write!(self.out, " {} ", self.binop_str(op));
				self.emit_expr(right);
			}
			Expr::Unary(op, expr) => {
				self.out.push_str(match op {
					UnaryOp::Neg => "-",
					UnaryOp::Not => "!",
				});
				self.emit_expr(expr);
			}
			Expr::Call(func, args) => {
				match func.as_ref() {
					Expr::Ident(name) if name == "pr" => {
						self.emit_print(args);
					}
					Expr::Ident(name) if name == "len" => {
						if args.len() == 1 {
							self.emit_expr(&args[0]);
							self.out.push_str(".len() as i64");
						}
					}
					Expr::Ident(name) if name == "psh" => {
						if args.len() == 2 {
							self.emit_expr(&args[0]);
							self.out.push_str(".push(");
							self.emit_expr(&args[1]);
							self.out.push(')');
						}
					}
					Expr::Ident(name) if name == "pop" => {
						if args.len() == 1 {
							self.emit_expr(&args[0]);
							self.out.push_str(".pop()");
						}
					}
					Expr::Ident(name) if name == "get" => {
						if args.len() == 2 {
							self.emit_expr(&args[0]);
							self.out.push('[');
							self.emit_expr(&args[1]);
							self.out.push_str(" as usize]");
						}
					}
					Expr::Ident(name) if name == "sq" => {
						if args.len() == 1 {
							self.emit_expr(&args[0]);
							self.out.push_str(".sqrt()");
						}
					}
					_ => {
						self.emit_expr(func);
						self.out.push('(');
						for (i, arg) in args.iter().enumerate() {
							if i > 0 {
								self.out.push_str(", ");
							}
							self.emit_expr(arg);
						}
						self.out.push(')');
					}
				}
			}
			Expr::MethodCall(obj, method, args) => {
				match method.as_str() {
					"sq" => {
						self.emit_receiver(obj);
						self.out.push_str(".sqrt()");
					}
					"map" => {
						self.emit_receiver(obj);
						self.out.push_str(".into_iter().map(");
						if let Some(arg) = args.first() {
							self.emit_expr(arg);
						}
						self.out.push_str(").collect::<Vec<_>>()");
					}
					"flr" => {
						self.emit_receiver(obj);
						self.out.push_str(".into_iter().filter(");
						if let Some(arg) = args.first() {
							self.emit_expr(arg);
						}
						self.out.push_str(").collect::<Vec<_>>()");
					}
					"fld" => {
						self.emit_receiver(obj);
						self.out.push_str(".into_iter().fold(");
						for (i, arg) in args.iter().enumerate() {
							if i > 0 {
								self.out.push_str(", ");
							}
							self.emit_expr(arg);
						}
						self.out.push(')');
					}
					_ => {
						self.emit_receiver(obj);
						let _ = write!(self.out, ".{}(", method);
						for (i, arg) in args.iter().enumerate() {
							if i > 0 {
								self.out.push_str(", ");
							}
							self.emit_expr(arg);
						}
						self.out.push(')');
					}
				}
			}
			Expr::Field(obj, field) => {
				self.emit_receiver(obj);
				let _ = write!(self.out, ".{}", field);
			}
			Expr::Index(obj, index) => {
				self.emit_expr(obj);
				self.out.push('[');
				self.emit_expr(index);
				self.out.push_str(" as usize]");
			}
			Expr::If(cond, then, els) => {
				self.out.push_str("if ");
				self.emit_expr(cond);
				self.out.push_str(" {\n");
				self.indent += 1;
				self.emit_block_body(then, true);
				self.indent -= 1;
				self.write_indent();
				if let Some(el) = els {
					self.out.push_str("} else {\n");
					self.indent += 1;
					self.emit_block_body(el, true);
					self.indent -= 1;
					self.write_indent();
					self.out.push('}');
				} else {
					self.out.push('}');
				}
			}
			Expr::Loop(body) => {
				self.out.push_str("loop {\n");
				self.indent += 1;
				self.emit_block_body(body, false);
				self.indent -= 1;
				self.write_indent();
				self.out.push('}');
			}
			Expr::Match(scrutinee, arms) => {
				self.out.push_str("match ");
				self.emit_expr(scrutinee);
				self.out.push_str(" {\n");
				self.indent += 1;
				for arm in arms {
					self.write_indent();
					self.emit_pattern(&arm.pattern);
					self.out.push_str(" => ");
					self.emit_expr(&arm.body);
					self.out.push_str(",\n");
				}
				self.indent -= 1;
				self.write_indent();
				self.out.push('}');
			}
			Expr::Block(block) => {
				self.out.push_str("{\n");
				self.indent += 1;
				self.emit_block_body(block, true);
				self.indent -= 1;
				self.write_indent();
				self.out.push('}');
			}
			Expr::Lambda(params, ret, body) => {
				self.out.push_str("|");
				for (i, p) in params.iter().enumerate() {
					if i > 0 {
						self.out.push_str(", ");
					}
					self.out.push_str(&p.name);
					if let Some(ty) = &p.ty {
						let _ = write!(self.out, ": {}", self.emit_type(ty));
					}
				}
				self.out.push_str("| ");
				if let Some(ret) = ret {
					let _ = write!(self.out, "-> {} ", self.emit_type(ret));
				}
				self.out.push_str("{\n");
				self.indent += 1;
				self.emit_block_body(body, true);
				self.indent -= 1;
				self.write_indent();
				self.out.push('}');
			}
			Expr::List(elems) => {
				self.out.push_str("vec![");
				for (i, e) in elems.iter().enumerate() {
					if i > 0 {
						self.out.push_str(", ");
					}
					self.emit_expr(e);
				}
				self.out.push(']');
			}
			Expr::StructLit(name, fields) => {
				let _ = write!(self.out, "{} {{ ", name);
				for (i, (fname, fval)) in fields.iter().enumerate() {
					if i > 0 {
						self.out.push_str(", ");
					}
					let _ = write!(self.out, "{}: ", fname);
					self.emit_expr(fval);
				}
				self.out.push_str(" }");
			}
			Expr::EnumVariant(ty, variant, args) => {
				let _ = write!(self.out, "{}::{}", ty, variant);
				if !args.is_empty() {
					self.out.push('(');
					for (i, a) in args.iter().enumerate() {
						if i > 0 {
							self.out.push_str(", ");
						}
						self.emit_expr(a);
					}
					self.out.push(')');
				}
			}
			Expr::Path(a, b) => {
				let _ = write!(self.out, "{}::{}", a, b);
			}
			Expr::Range(start, end) => {
				self.emit_expr(start);
				self.out.push_str("..");
				self.emit_expr(end);
			}
		}
	}

	fn needs_parens_as_receiver(expr: &Expr) -> bool {
		matches!(expr, Expr::Binary(..) | Expr::Unary(..))
	}

	fn emit_receiver(&mut self, expr: &Expr) {
		if Self::needs_parens_as_receiver(expr) {
			self.out.push('(');
			self.emit_expr(expr);
			self.out.push(')');
		} else {
			self.emit_expr(expr);
		}
	}

	fn emit_print(&mut self, args: &[Expr]) {
		if args.is_empty() {
			self.out.push_str("println!()");
			return;
		}
		if args.len() == 1 {
			if let Expr::Str(s) = &args[0] {
				let _ = write!(self.out, "println!(\"{}\")", s);
				return;
			}
			self.out.push_str("println!(\"{:?}\", ");
			self.emit_expr(&args[0]);
			self.out.push(')');
			return;
		}
		let fmt: Vec<&str> = args.iter().map(|_| "{:?}").collect();
		let _ = write!(self.out, "println!(\"{}\"", fmt.join(" "));
		for arg in args {
			self.out.push_str(", ");
			self.emit_expr(arg);
		}
		self.out.push(')');
	}

	fn emit_pattern(&mut self, pat: &Pattern) {
		match pat {
			Pattern::Ident(name) => { self.out.push_str(name); }
			Pattern::EnumVariant(ty, variant, bindings) => {
				let _ = write!(self.out, "{}::{}", ty, variant);
				if !bindings.is_empty() {
					self.out.push('(');
					self.out.push_str(&bindings.join(", "));
					self.out.push(')');
				}
			}
			Pattern::Literal(expr) => { self.emit_expr(expr); }
			Pattern::Wildcard => { self.out.push('_'); }
		}
	}

	fn binop_str(&self, op: &BinOp) -> &'static str {
		match op {
			BinOp::Add => "+",
			BinOp::Sub => "-",
			BinOp::Mul => "*",
			BinOp::Div => "/",
			BinOp::Mod => "%",
			BinOp::Eq => "==",
			BinOp::Ne => "!=",
			BinOp::Lt => "<",
			BinOp::Le => "<=",
			BinOp::Gt => ">",
			BinOp::Ge => ">=",
			BinOp::And => "&&",
			BinOp::Or => "||",
		}
	}

	fn map_self_ident(&self, name: &str) -> String {
		if name == "s" && self.impl_self_ty.is_some() {
			"self".into()
		} else {
			name.into()
		}
	}

}

#[cfg(test)]
mod tests {
	use super::*;
	use rl_lexer::lex;
	use rl_parser::parser::parse;

	fn compile(input: &str) -> String {
		let tokens = lex(input).unwrap();
		let program = parse(tokens).unwrap();
		emit(&program)
	}

	#[test]
	fn test_hello_world() {
		let rust = compile(r#"fn main(){pr("Hello")}"#);
		assert!(rust.contains("println!(\"Hello\")"));
		assert!(rust.contains("fn main()"));
	}

	#[test]
	fn test_fib() {
		let rust = compile("fn fib(n:int)->int{if n<=1{n}el{fib(n-1)+fib(n-2)}}\nfn main(){pr(fib(10))}");
		assert!(rust.contains("fn fib(n: i64) -> i64"));
		assert!(rust.contains("if n <= 1"));
		assert!(rust.contains("} else {"));
		assert!(rust.contains("println!"));
	}

	#[test]
	fn test_variables() {
		let rust = compile("fn main(){x=42;y=x+8;pr(y)}");
		assert!(rust.contains("let mut x = 42"));
		assert!(rust.contains("let mut y = x + 8"));
	}

	#[test]
	fn test_struct() {
		let rust = compile("st Pt{x:flt;y:flt}");
		assert!(rust.contains("#[derive(Clone, Debug)]"));
		assert!(rust.contains("struct Pt"));
		assert!(rust.contains("x: f64"));
	}

	#[test]
	fn test_enum() {
		let rust = compile("en Shp{Cir(flt);Rct(flt,flt)}");
		assert!(rust.contains("enum Shp"));
		assert!(rust.contains("Cir(f64)"));
		assert!(rust.contains("Rct(f64, f64)"));
	}

	#[test]
	fn test_impl_self() {
		let rust = compile("st Pt{x:flt;y:flt}\nim Pt{fn dst(s,o:Pt)->flt{s.x}}");
		assert!(rust.contains("&self"));
		assert!(rust.contains("self.x"));
	}

	#[test]
	fn test_list() {
		let rust = compile("fn main(){ns=[1,2,3]}");
		assert!(rust.contains("vec![1, 2, 3]"));
	}
}
