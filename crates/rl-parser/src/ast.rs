#[derive(Debug, Clone, PartialEq)]
pub struct Program {
	pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
	Fn(FnDef),
	Struct(StructDef),
	Enum(EnumDef),
	Trait(TraitDef),
	Impl(ImplBlock),
	Use(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnDef {
	pub name: String,
	pub params: Vec<Param>,
	pub ret: Option<Ty>,
	pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
	pub name: String,
	pub ty: Option<Ty>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
	pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
	Expr(Expr),
	Assign(String, Expr),
	Return(Option<Expr>),
	Break(Option<Expr>),
	Continue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
	Int(i64),
	Float(f64),
	Str(String),
	Char(char),
	Bool(bool),
	Ident(String),
	Binary(Box<Expr>, BinOp, Box<Expr>),
	Unary(UnaryOp, Box<Expr>),
	Call(Box<Expr>, Vec<Expr>),
	MethodCall(Box<Expr>, String, Vec<Expr>),
	Field(Box<Expr>, String),
	Index(Box<Expr>, Box<Expr>),
	If(Box<Expr>, Block, Option<Block>),
	Loop(Block),
	Match(Box<Expr>, Vec<MatchArm>),
	Block(Block),
	Lambda(Vec<Param>, Option<Ty>, Block),
	List(Vec<Expr>),
	StructLit(String, Vec<(String, Expr)>),
	EnumVariant(String, String, Vec<Expr>),
	Path(String, String),
	Range(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
	pub pattern: Pattern,
	pub body: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
	Ident(String),
	EnumVariant(String, String, Vec<String>),
	Literal(Expr),
	Wildcard,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
	Add,
	Sub,
	Mul,
	Div,
	Mod,
	Eq,
	Ne,
	Lt,
	Le,
	Gt,
	Ge,
	And,
	Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
	Neg,
	Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
	Named(String),
	Generic(String, Vec<Ty>),
	Unit,
	Tuple(Vec<Ty>),
	SelfTy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDef {
	pub name: String,
	pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
	pub name: String,
	pub ty: Ty,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDef {
	pub name: String,
	pub variants: Vec<Variant>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
	pub name: String,
	pub fields: Vec<Ty>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraitDef {
	pub name: String,
	pub methods: Vec<FnDef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImplBlock {
	pub ty: String,
	pub trait_name: Option<String>,
	pub methods: Vec<FnDef>,
}
