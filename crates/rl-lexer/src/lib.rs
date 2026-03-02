use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip r"--[^\n]*")]
pub enum Token {
	// Keywords
	#[token("fn")]
	Fn,
	#[token("if")]
	If,
	#[token("el")]
	El,
	#[token("mt")]
	Mt,
	#[token("lp")]
	Lp,
	#[token("br")]
	Br,
	#[token("cn")]
	Cn,
	#[token("rt")]
	Rt,
	#[token("st")]
	St,
	#[token("en")]
	En,
	#[token("tr")]
	Tr,
	#[token("im")]
	Im,
	#[token("us")]
	Us,

	// Boolean literals
	#[token("T")]
	True,
	#[token("F")]
	False,

	// Literals
	#[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().ok())]
	Float(f64),
	#[regex(r"[0-9]+", |lex| lex.slice().parse::<i64>().ok(), priority = 2)]
	Int(i64),
	#[regex(r#""([^"\\]|\\.)*""#, |lex| {
		let s = lex.slice();
		Some(s[1..s.len()-1].to_string())
	})]
	Str(String),
	#[regex(r"'([^'\\]|\\.)'", |lex| {
		let s = lex.slice();
		s[1..s.len()-1].chars().next()
	})]
	Char(char),

	// Identifier
	#[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string(), priority = 1)]
	Ident(String),

	// Operators
	#[token("+")]
	Plus,
	#[token("-")]
	Minus,
	#[token("*")]
	Star,
	#[token("/")]
	Slash,
	#[token("%")]
	Percent,
	#[token("=")]
	Eq,
	#[token("==")]
	EqEq,
	#[token("!=")]
	Ne,
	#[token("<")]
	Lt,
	#[token("<=")]
	Le,
	#[token(">")]
	Gt,
	#[token(">=")]
	Ge,
	#[token("&&")]
	And,
	#[token("||")]
	Or,
	#[token("!")]
	Not,
	#[token("->")]
	Arrow,
	#[token("=>")]
	FatArrow,
	#[token("::")]
	ColonColon,
	#[token("..")]
	DotDot,

	// Delimiters
	#[token("(")]
	LParen,
	#[token(")")]
	RParen,
	#[token("{")]
	LBrace,
	#[token("}")]
	RBrace,
	#[token("[")]
	LBracket,
	#[token("]")]
	RBracket,
	#[token(",")]
	Comma,
	#[token(":")]
	Colon,
	#[token(";")]
	Semi,
	#[token(".")]
	Dot,
	#[token("&")]
	Amp,
}

pub fn lex(input: &str) -> Result<Vec<Token>, String> {
	let mut tokens = Vec::new();
	let mut lexer = Token::lexer(input);
	while let Some(tok) = lexer.next() {
		match tok {
			Ok(t) => tokens.push(t),
			Err(()) => {
				return Err(format!(
					"unexpected character at position {}",
					lexer.span().start
				));
			}
		}
	}
	Ok(tokens)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_hello_world() {
		let tokens = lex(r#"fn main(){pr("Hello")}"#).unwrap();
		assert_eq!(
			tokens,
			vec![
				Token::Fn,
				Token::Ident("main".into()),
				Token::LParen,
				Token::RParen,
				Token::LBrace,
				Token::Ident("pr".into()),
				Token::LParen,
				Token::Str("Hello".into()),
				Token::RParen,
				Token::RBrace,
			]
		);
	}

	#[test]
	fn test_fib() {
		let tokens = lex("fn fib(n:int)->int{if n<=1{n}el{fib(n-1)+fib(n-2)}}").unwrap();
		assert!(tokens.contains(&Token::Fn));
		assert!(tokens.contains(&Token::If));
		assert!(tokens.contains(&Token::El));
		assert!(tokens.contains(&Token::Le));
		assert!(tokens.contains(&Token::Arrow));
	}

	#[test]
	fn test_comment() {
		let tokens = lex("-- this is a comment\nfn main(){}").unwrap();
		assert_eq!(tokens[0], Token::Fn);
	}

	#[test]
	fn test_bool_literals() {
		let tokens = lex("T F").unwrap();
		assert_eq!(tokens, vec![Token::True, Token::False]);
	}

	#[test]
	fn test_float() {
		let tokens = lex("3.14").unwrap();
		assert_eq!(tokens, vec![Token::Float(3.14)]);
	}
}
