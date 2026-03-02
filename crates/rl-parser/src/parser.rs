use rl_lexer::Token;

use crate::ast::*;

pub struct Parser {
	tokens: Vec<Token>,
	pos: usize,
}

impl Parser {
	pub fn new(tokens: Vec<Token>) -> Self {
		Self { tokens, pos: 0 }
	}

	fn peek(&self) -> Option<&Token> {
		self.tokens.get(self.pos)
	}

	fn advance(&mut self) -> Option<Token> {
		let tok = self.tokens.get(self.pos).cloned();
		self.pos += 1;
		tok
	}

	fn expect(&mut self, expected: &Token) -> Result<(), String> {
		match self.advance() {
			Some(ref t) if t == expected => Ok(()),
			Some(t) => Err(format!("expected {:?}, got {:?} at pos {}", expected, t, self.pos - 1)),
			None => Err(format!("expected {:?}, got EOF", expected)),
		}
	}

	fn expect_ident(&mut self) -> Result<String, String> {
		match self.advance() {
			Some(Token::Ident(s)) => Ok(s),
			Some(t) => Err(format!("expected identifier, got {:?} at pos {}", t, self.pos - 1)),
			None => Err("expected identifier, got EOF".into()),
		}
	}

	fn at(&self, tok: &Token) -> bool {
		self.peek().map_or(false, |t| t == tok)
	}

	fn at_ident(&self) -> bool {
		matches!(self.peek(), Some(Token::Ident(_)))
	}

	fn eat(&mut self, tok: &Token) -> bool {
		if self.at(tok) {
			self.advance();
			true
		} else {
			false
		}
	}

	pub fn parse_program(&mut self) -> Result<Program, String> {
		let mut items = Vec::new();
		while self.peek().is_some() {
			items.push(self.parse_item()?);
		}
		Ok(Program { items })
	}

	fn parse_item(&mut self) -> Result<Item, String> {
		match self.peek() {
			Some(Token::Fn) => Ok(Item::Fn(self.parse_fn_def()?)),
			Some(Token::St) => Ok(Item::Struct(self.parse_struct_def()?)),
			Some(Token::En) => Ok(Item::Enum(self.parse_enum_def()?)),
			Some(Token::Tr) => Ok(Item::Trait(self.parse_trait_def()?)),
			Some(Token::Im) => Ok(Item::Impl(self.parse_impl_block()?)),
			Some(Token::Us) => {
				self.advance();
				let name = self.expect_ident()?;
				Ok(Item::Use(name))
			}
			Some(t) => Err(format!("expected item, got {:?} at pos {}", t, self.pos)),
			None => Err("expected item, got EOF".into()),
		}
	}

	fn parse_fn_def(&mut self) -> Result<FnDef, String> {
		self.expect(&Token::Fn)?;
		let name = self.expect_ident()?;
		self.expect(&Token::LParen)?;
		let params = self.parse_params()?;
		self.expect(&Token::RParen)?;
		let ret = if self.eat(&Token::Arrow) {
			Some(self.parse_type()?)
		} else {
			None
		};
		let body = if self.at(&Token::LBrace) {
			self.parse_block()?
		} else {
			Block { stmts: vec![] }
		};
		Ok(FnDef { name, params, ret, body })
	}

	fn parse_params(&mut self) -> Result<Vec<Param>, String> {
		let mut params = Vec::new();
		if self.at(&Token::RParen) {
			return Ok(params);
		}
		params.push(self.parse_param()?);
		while self.eat(&Token::Comma) {
			params.push(self.parse_param()?);
		}
		Ok(params)
	}

	fn parse_param(&mut self) -> Result<Param, String> {
		let name = self.expect_ident()?;
		let ty = if self.eat(&Token::Colon) {
			Some(self.parse_type()?)
		} else {
			None
		};
		Ok(Param { name, ty })
	}

	fn parse_type(&mut self) -> Result<Ty, String> {
		if self.at(&Token::LParen) {
			self.advance();
			if self.at(&Token::RParen) {
				self.advance();
				return Ok(Ty::Unit);
			}
			let mut types = vec![self.parse_type()?];
			while self.eat(&Token::Comma) {
				types.push(self.parse_type()?);
			}
			self.expect(&Token::RParen)?;
			if types.len() == 1 {
				return Ok(types.into_iter().next().unwrap());
			}
			return Ok(Ty::Tuple(types));
		}
		let name = self.expect_ident()?;
		if name == "s" && !self.at(&Token::LBracket) {
			return Ok(Ty::SelfTy);
		}
		if self.eat(&Token::LBracket) {
			let mut args = vec![self.parse_type()?];
			while self.eat(&Token::Comma) {
				args.push(self.parse_type()?);
			}
			self.expect(&Token::RBracket)?;
			Ok(Ty::Generic(name, args))
		} else {
			Ok(Ty::Named(name))
		}
	}

	fn parse_block(&mut self) -> Result<Block, String> {
		self.expect(&Token::LBrace)?;
		let mut stmts = Vec::new();
		while !self.at(&Token::RBrace) && self.peek().is_some() {
			stmts.push(self.parse_stmt()?);
			self.eat(&Token::Semi);
		}
		self.expect(&Token::RBrace)?;
		Ok(Block { stmts })
	}

	fn parse_stmt(&mut self) -> Result<Stmt, String> {
		match self.peek() {
			Some(Token::Rt) => {
				self.advance();
				if self.at(&Token::RBrace) || self.at(&Token::Semi) {
					Ok(Stmt::Return(None))
				} else {
					Ok(Stmt::Return(Some(self.parse_expr()?)))
				}
			}
			Some(Token::Br) => {
				self.advance();
				if self.at(&Token::RBrace) || self.at(&Token::Semi) {
					Ok(Stmt::Break(None))
				} else {
					Ok(Stmt::Break(Some(self.parse_expr()?)))
				}
			}
			Some(Token::Cn) => {
				self.advance();
				Ok(Stmt::Continue)
			}
			_ => {
				let expr = self.parse_expr()?;
				if self.eat(&Token::Eq) {
					if let Expr::Ident(name) = expr {
						let val = self.parse_expr()?;
						Ok(Stmt::Assign(name, val))
					} else {
						Err("can only assign to identifiers".into())
					}
				} else {
					Ok(Stmt::Expr(expr))
				}
			}
		}
	}

	fn parse_expr(&mut self) -> Result<Expr, String> {
		self.parse_or()
	}

	fn parse_or(&mut self) -> Result<Expr, String> {
		let mut left = self.parse_and_expr()?;
		while self.at(&Token::Or) {
			self.advance();
			let right = self.parse_and_expr()?;
			left = Expr::Binary(Box::new(left), BinOp::Or, Box::new(right));
		}
		Ok(left)
	}

	fn parse_and_expr(&mut self) -> Result<Expr, String> {
		let mut left = self.parse_comparison()?;
		while self.at(&Token::And) {
			self.advance();
			let right = self.parse_comparison()?;
			left = Expr::Binary(Box::new(left), BinOp::And, Box::new(right));
		}
		Ok(left)
	}

	fn parse_comparison(&mut self) -> Result<Expr, String> {
		let mut left = self.parse_addition()?;
		loop {
			let op = match self.peek() {
				Some(Token::EqEq) => BinOp::Eq,
				Some(Token::Ne) => BinOp::Ne,
				Some(Token::Lt) => BinOp::Lt,
				Some(Token::Le) => BinOp::Le,
				Some(Token::Gt) => BinOp::Gt,
				Some(Token::Ge) => BinOp::Ge,
				_ => break,
			};
			self.advance();
			let right = self.parse_addition()?;
			left = Expr::Binary(Box::new(left), op, Box::new(right));
		}
		Ok(left)
	}

	fn parse_addition(&mut self) -> Result<Expr, String> {
		let mut left = self.parse_multiplication()?;
		loop {
			let op = match self.peek() {
				Some(Token::Plus) => BinOp::Add,
				Some(Token::Minus) => BinOp::Sub,
				_ => break,
			};
			self.advance();
			let right = self.parse_multiplication()?;
			left = Expr::Binary(Box::new(left), op, Box::new(right));
		}
		Ok(left)
	}

	fn parse_multiplication(&mut self) -> Result<Expr, String> {
		let mut left = self.parse_unary()?;
		loop {
			let op = match self.peek() {
				Some(Token::Star) => BinOp::Mul,
				Some(Token::Slash) => BinOp::Div,
				Some(Token::Percent) => BinOp::Mod,
				_ => break,
			};
			self.advance();
			let right = self.parse_unary()?;
			left = Expr::Binary(Box::new(left), op, Box::new(right));
		}
		Ok(left)
	}

	fn parse_unary(&mut self) -> Result<Expr, String> {
		match self.peek() {
			Some(Token::Minus) => {
				self.advance();
				let expr = self.parse_unary()?;
				Ok(Expr::Unary(UnaryOp::Neg, Box::new(expr)))
			}
			Some(Token::Not) => {
				self.advance();
				let expr = self.parse_unary()?;
				Ok(Expr::Unary(UnaryOp::Not, Box::new(expr)))
			}
			_ => self.parse_postfix(),
		}
	}

	fn parse_postfix(&mut self) -> Result<Expr, String> {
		let mut expr = self.parse_primary()?;
		loop {
			if self.at(&Token::Dot) {
				self.advance();
				let name = self.expect_ident()?;
				if self.at(&Token::LParen) {
					self.advance();
					let args = self.parse_args()?;
					self.expect(&Token::RParen)?;
					expr = Expr::MethodCall(Box::new(expr), name, args);
				} else {
					expr = Expr::Field(Box::new(expr), name);
				}
			} else if self.at(&Token::LParen) {
				self.advance();
				let args = self.parse_args()?;
				self.expect(&Token::RParen)?;
				expr = Expr::Call(Box::new(expr), args);
			} else if self.at(&Token::LBracket) {
				self.advance();
				let index = self.parse_expr()?;
				self.expect(&Token::RBracket)?;
				expr = Expr::Index(Box::new(expr), Box::new(index));
			} else {
				break;
			}
		}
		Ok(expr)
	}

	fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
		let mut args = Vec::new();
		if self.at(&Token::RParen) {
			return Ok(args);
		}
		args.push(self.parse_expr()?);
		while self.eat(&Token::Comma) {
			args.push(self.parse_expr()?);
		}
		Ok(args)
	}

	fn parse_primary(&mut self) -> Result<Expr, String> {
		match self.peek().cloned() {
			Some(Token::Int(n)) => {
				self.advance();
				Ok(Expr::Int(n))
			}
			Some(Token::Float(f)) => {
				self.advance();
				Ok(Expr::Float(f))
			}
			Some(Token::Str(s)) => {
				self.advance();
				Ok(Expr::Str(s))
			}
			Some(Token::Char(c)) => {
				self.advance();
				Ok(Expr::Char(c))
			}
			Some(Token::True) => {
				self.advance();
				Ok(Expr::Bool(true))
			}
			Some(Token::False) => {
				self.advance();
				Ok(Expr::Bool(false))
			}
			Some(Token::Fn) => {
				self.advance();
				self.expect(&Token::LParen)?;
				let params = self.parse_params()?;
				self.expect(&Token::RParen)?;
				let ret = if self.eat(&Token::Arrow) {
					Some(self.parse_type()?)
				} else {
					None
				};
				let body = self.parse_block()?;
				Ok(Expr::Lambda(params, ret, body))
			}
			Some(Token::If) => {
				self.advance();
				let cond = self.parse_expr()?;
				let then = self.parse_block()?;
				let els = if self.eat(&Token::El) {
					Some(self.parse_block()?)
				} else {
					None
				};
				Ok(Expr::If(Box::new(cond), then, els))
			}
			Some(Token::Lp) => {
				self.advance();
				let body = self.parse_block()?;
				Ok(Expr::Loop(body))
			}
			Some(Token::Mt) => {
				self.advance();
				let scrutinee = self.parse_expr()?;
				self.expect(&Token::LBrace)?;
				let mut arms = Vec::new();
				while !self.at(&Token::RBrace) {
					let pat = self.parse_pattern()?;
					self.expect(&Token::FatArrow)?;
					let body = self.parse_expr()?;
					arms.push(MatchArm { pattern: pat, body });
					self.eat(&Token::Semi);
				}
				self.expect(&Token::RBrace)?;
				Ok(Expr::Match(Box::new(scrutinee), arms))
			}
			Some(Token::LParen) => {
				self.advance();
				if self.at(&Token::RParen) {
					self.advance();
					return Ok(Expr::Ident("()".into()));
				}
				let expr = self.parse_expr()?;
				self.expect(&Token::RParen)?;
				Ok(expr)
			}
			Some(Token::LBracket) => {
				self.advance();
				let mut elems = Vec::new();
				if !self.at(&Token::RBracket) {
					elems.push(self.parse_expr()?);
					while self.eat(&Token::Comma) {
						elems.push(self.parse_expr()?);
					}
				}
				self.expect(&Token::RBracket)?;
				Ok(Expr::List(elems))
			}
			Some(Token::Ident(name)) => {
				self.advance();
				if self.at(&Token::ColonColon) {
					self.advance();
					let variant = self.expect_ident()?;
					if self.at(&Token::LParen) {
						self.advance();
						let args = self.parse_args()?;
						self.expect(&Token::RParen)?;
						Ok(Expr::EnumVariant(name, variant, args))
					} else {
						Ok(Expr::Path(name, variant))
					}
				} else if self.at(&Token::LBrace) {
					let saved = self.pos;
					self.advance();
					if self.at_ident() {
						let field_name_pos = self.pos;
						let field_name = self.expect_ident()?;
						if self.at(&Token::Colon) {
							self.advance();
							let val = self.parse_expr()?;
							let mut fields = vec![(field_name, val)];
							while self.eat(&Token::Comma) {
								let fname = self.expect_ident()?;
								self.expect(&Token::Colon)?;
								let fval = self.parse_expr()?;
								fields.push((fname, fval));
							}
							self.expect(&Token::RBrace)?;
							Ok(Expr::StructLit(name, fields))
						} else {
							self.pos = field_name_pos;
							self.pos = saved;
							Ok(Expr::Ident(name))
						}
					} else {
						self.pos = saved;
						Ok(Expr::Ident(name))
					}
				} else {
					Ok(Expr::Ident(name))
				}
			}
			Some(t) => Err(format!("unexpected token {:?} at pos {}", t, self.pos)),
			None => Err("unexpected EOF".into()),
		}
	}

	fn parse_pattern(&mut self) -> Result<Pattern, String> {
		match self.peek().cloned() {
			Some(Token::Ident(name)) => {
				self.advance();
				if self.at(&Token::ColonColon) {
					self.advance();
					let variant = self.expect_ident()?;
					if self.eat(&Token::LParen) {
						let mut bindings = Vec::new();
						if !self.at(&Token::RParen) {
							bindings.push(self.expect_ident()?);
							while self.eat(&Token::Comma) {
								bindings.push(self.expect_ident()?);
							}
						}
						self.expect(&Token::RParen)?;
						Ok(Pattern::EnumVariant(name, variant, bindings))
					} else {
						Ok(Pattern::EnumVariant(name, variant, vec![]))
					}
				} else {
					Ok(Pattern::Ident(name))
				}
			}
			Some(Token::Int(n)) => {
				self.advance();
				Ok(Pattern::Literal(Expr::Int(n)))
			}
			Some(Token::Str(s)) => {
				self.advance();
				Ok(Pattern::Literal(Expr::Str(s)))
			}
			Some(Token::True) => {
				self.advance();
				Ok(Pattern::Literal(Expr::Bool(true)))
			}
			Some(Token::False) => {
				self.advance();
				Ok(Pattern::Literal(Expr::Bool(false)))
			}
			Some(t) => Err(format!("unexpected token in pattern: {:?}", t)),
			None => Err("unexpected EOF in pattern".into()),
		}
	}

	fn parse_struct_def(&mut self) -> Result<StructDef, String> {
		self.expect(&Token::St)?;
		let name = self.expect_ident()?;
		self.expect(&Token::LBrace)?;
		let mut fields = Vec::new();
		while !self.at(&Token::RBrace) {
			let fname = self.expect_ident()?;
			self.expect(&Token::Colon)?;
			let fty = self.parse_type()?;
			fields.push(Field { name: fname, ty: fty });
			if !self.eat(&Token::Semi) {
				self.eat(&Token::Comma);
			}
		}
		self.expect(&Token::RBrace)?;
		Ok(StructDef { name, fields })
	}

	fn parse_enum_def(&mut self) -> Result<EnumDef, String> {
		self.expect(&Token::En)?;
		let name = self.expect_ident()?;
		self.expect(&Token::LBrace)?;
		let mut variants = Vec::new();
		while !self.at(&Token::RBrace) {
			let vname = self.expect_ident()?;
			let fields = if self.eat(&Token::LParen) {
				let mut tys = Vec::new();
				if !self.at(&Token::RParen) {
					tys.push(self.parse_type()?);
					while self.eat(&Token::Comma) {
						tys.push(self.parse_type()?);
					}
				}
				self.expect(&Token::RParen)?;
				tys
			} else {
				vec![]
			};
			variants.push(Variant { name: vname, fields });
			if !self.eat(&Token::Semi) {
				self.eat(&Token::Comma);
			}
		}
		self.expect(&Token::RBrace)?;
		Ok(EnumDef { name, variants })
	}

	fn parse_trait_def(&mut self) -> Result<TraitDef, String> {
		self.expect(&Token::Tr)?;
		let name = self.expect_ident()?;
		self.expect(&Token::LBrace)?;
		let mut methods = Vec::new();
		while !self.at(&Token::RBrace) {
			methods.push(self.parse_fn_def()?);
			self.eat(&Token::Semi);
		}
		self.expect(&Token::RBrace)?;
		Ok(TraitDef { name, methods })
	}

	fn parse_impl_block(&mut self) -> Result<ImplBlock, String> {
		self.expect(&Token::Im)?;
		let first = self.expect_ident()?;
		let (ty, trait_name) = if self.peek() == Some(&Token::Ident("for".into())) {
			self.advance();
			let ty = self.expect_ident()?;
			(ty, Some(first))
		} else {
			(first, None)
		};
		self.expect(&Token::LBrace)?;
		let mut methods = Vec::new();
		while !self.at(&Token::RBrace) {
			methods.push(self.parse_fn_def()?);
			self.eat(&Token::Semi);
		}
		self.expect(&Token::RBrace)?;
		Ok(ImplBlock { ty, trait_name, methods })
	}
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, String> {
	let mut parser = Parser::new(tokens);
	parser.parse_program()
}

#[cfg(test)]
mod tests {
	use super::*;
	use rl_lexer::lex;

	#[test]
	fn test_hello_world() {
		let tokens = lex(r#"fn main(){pr("Hello")}"#).unwrap();
		let prog = parse(tokens).unwrap();
		assert_eq!(prog.items.len(), 1);
		if let Item::Fn(f) = &prog.items[0] {
			assert_eq!(f.name, "main");
			assert_eq!(f.params.len(), 0);
		} else {
			panic!("expected fn");
		}
	}

	#[test]
	fn test_fib() {
		let tokens = lex("fn fib(n:int)->int{if n<=1{n}el{fib(n-1)+fib(n-2)}}").unwrap();
		let prog = parse(tokens).unwrap();
		assert_eq!(prog.items.len(), 1);
	}

	#[test]
	fn test_variables() {
		let tokens = lex("fn main(){x=42;y=x+8;pr(y)}").unwrap();
		let prog = parse(tokens).unwrap();
		if let Item::Fn(f) = &prog.items[0] {
			assert_eq!(f.body.stmts.len(), 3);
		}
	}

	#[test]
	fn test_struct() {
		let tokens = lex("st Pt{x:flt;y:flt}").unwrap();
		let prog = parse(tokens).unwrap();
		if let Item::Struct(s) = &prog.items[0] {
			assert_eq!(s.name, "Pt");
			assert_eq!(s.fields.len(), 2);
		}
	}

	#[test]
	fn test_enum() {
		let tokens = lex("en Shp{Cir(flt);Rct(flt,flt)}").unwrap();
		let prog = parse(tokens).unwrap();
		if let Item::Enum(e) = &prog.items[0] {
			assert_eq!(e.name, "Shp");
			assert_eq!(e.variants.len(), 2);
		}
	}

	#[test]
	fn test_impl() {
		let tokens = lex("im Pt{fn dst(s,o:Pt)->flt{s.x}}").unwrap();
		let prog = parse(tokens).unwrap();
		if let Item::Impl(i) = &prog.items[0] {
			assert_eq!(i.ty, "Pt");
			assert_eq!(i.methods.len(), 1);
		}
	}

	#[test]
	fn test_match() {
		let tokens = lex("fn f(s:Shp)->flt{mt s{Shp::Cir(r)=>3.14*r*r;Shp::Rct(w,h)=>w*h}}").unwrap();
		let prog = parse(tokens).unwrap();
		assert_eq!(prog.items.len(), 1);
	}

	#[test]
	fn test_list() {
		let tokens = lex("fn main(){ns=[1,2,3]}").unwrap();
		let prog = parse(tokens).unwrap();
		assert_eq!(prog.items.len(), 1);
	}

	#[test]
	fn test_lambda() {
		let tokens = lex("fn main(){sq=ns.map(fn(x:int)->int{x*x})}").unwrap();
		let prog = parse(tokens).unwrap();
		assert_eq!(prog.items.len(), 1);
	}

	#[test]
	fn test_trait() {
		let tokens = lex("tr Add{fn add(s,o)->s}").unwrap();
		let prog = parse(tokens).unwrap();
		if let Item::Trait(t) = &prog.items[0] {
			assert_eq!(t.name, "Add");
		}
	}

	#[test]
	fn test_impl_for_trait() {
		let tokens = lex("im Add for Pt{fn add(s,o:Pt)->Pt{Pt{x:s.x+o.x,y:s.y+o.y}}}").unwrap();
		let prog = parse(tokens).unwrap();
		if let Item::Impl(i) = &prog.items[0] {
			assert_eq!(i.trait_name, Some("Add".into()));
			assert_eq!(i.ty, "Pt");
		}
	}
}
