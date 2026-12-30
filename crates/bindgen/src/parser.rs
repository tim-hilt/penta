//! Parser: tokens to declarations. Syntax errors name what was expected and
//! what was found; after one, parsing resumes at the next declaration, so that
//! one run reports every file's errors.

use crate::diagnostic::{Diagnostic, Pos};
use crate::lexer::{Kind, Token, tokenize};
use crate::syntax::*;

const DECLARATIONS: [&str; 8] = [
    "fn", "import", "start", "record", "enum", "error", "object", "callback",
];

/// The declarations of one file, and every problem found in it.
pub fn parse(file: &str, source: &str) -> (Vec<Item>, Vec<Diagnostic>) {
    let mut errors = Vec::new();
    let tokens = tokenize(file, source, &mut errors);
    let mut parser = Parser {
        file,
        tokens,
        at: 0,
    };
    let mut items = Vec::new();
    while parser.peek() != &Kind::End {
        let start = parser.at;
        match parser.item() {
            Ok(item) => items.push(item),
            Err(error) => {
                errors.push(error);
                parser.resume_after(start);
            }
        }
    }
    errors.sort_by_key(|e| (e.pos.line, e.pos.column));
    (items, errors)
}

type Parse<T> = Result<T, Diagnostic>;

struct Parser<'a> {
    file: &'a str,
    tokens: Vec<Token>,
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> &Kind {
        &self.tokens[self.at].kind
    }

    fn pos(&self) -> Pos {
        self.tokens[self.at].pos
    }

    fn advance(&mut self) {
        if self.peek() != &Kind::End {
            self.at += 1;
        }
    }

    fn fail<T>(&self, expected: &str) -> Parse<T> {
        let found = match self.peek() {
            Kind::Ident(name) => format!("`{name}`"),
            Kind::Doc(_) => "a documentation comment".to_owned(),
            Kind::Symbol(symbol) => format!("`{symbol}`"),
            Kind::End => "the end of the file".to_owned(),
        };
        Err(Diagnostic::new(
            self.file,
            self.pos(),
            format!("expected {expected}, found {found}"),
        ))
    }

    fn at_symbol(&self, symbol: &str) -> bool {
        matches!(self.peek(), Kind::Symbol(found) if *found == symbol)
    }

    fn eat(&mut self, symbol: &str) -> bool {
        let found = self.at_symbol(symbol);
        if found {
            self.advance();
        }
        found
    }

    fn expect(&mut self, symbol: &str) -> Parse<()> {
        if self.eat(symbol) {
            Ok(())
        } else {
            self.fail(&format!("`{symbol}`"))
        }
    }

    fn at_word(&self, word: &str) -> bool {
        matches!(self.peek(), Kind::Ident(name) if name == word)
    }

    fn eat_word(&mut self, word: &str) -> bool {
        let found = self.at_word(word);
        if found {
            self.advance();
        }
        found
    }

    fn name(&mut self, what: &str) -> Parse<Name> {
        let Kind::Ident(text) = self.peek() else {
            return self.fail(what);
        };
        let name = Name {
            text: text.clone(),
            pos: self.pos(),
        };
        self.advance();
        Ok(name)
    }

    /// `a` or `a::b::c`, kept as one name at the place of its first segment.
    fn path(&mut self) -> Parse<Name> {
        let mut path = self.name("a Rust path")?;
        while self.eat("::") {
            let segment = self.name("a name after `::`")?;
            path.text = format!("{}::{}", path.text, segment.text);
        }
        Ok(path)
    }

    fn docs(&mut self) -> String {
        let mut lines = Vec::new();
        while let Kind::Doc(line) = self.peek() {
            lines.push(line.clone());
            self.advance();
        }
        lines.join("\n")
    }

    /// Skips what is left of the declaration that began at token `start`: to
    /// the next declaration keyword outside every `{ }`, past the failure.
    fn resume_after(&mut self, start: usize) {
        let mut depth = 0usize;
        let mut at = start;
        while self.tokens[at].kind != Kind::End {
            match &self.tokens[at].kind {
                Kind::Symbol("{") => depth += 1,
                Kind::Symbol("}") => depth = depth.saturating_sub(1),
                Kind::Ident(word)
                    if depth == 0
                        && at > start
                        && at >= self.at
                        && DECLARATIONS.contains(&word.as_str()) =>
                {
                    break;
                }
                _ => {}
            }
            at += 1;
        }
        self.at = at.max(start + 1);
    }

    /// `{ member, member }`; the members are separated by commas if `separated`.
    fn block<T>(
        &mut self,
        separated: bool,
        mut member: impl FnMut(&mut Self) -> Parse<T>,
    ) -> Parse<Vec<T>> {
        self.expect("{")?;
        let mut members = Vec::new();
        while !self.at_symbol("}") {
            members.push(member(self)?);
            if separated && !self.eat(",") {
                break;
            }
        }
        self.expect("}")?;
        Ok(members)
    }

    fn item(&mut self) -> Parse<Item> {
        let docs = self.docs();
        let Kind::Ident(word) = self.peek().clone() else {
            return self.fail("a declaration");
        };
        let word_pos = self.pos();
        self.advance();
        match word.as_str() {
            "fn" => {
                let signature = self.signature(false)?;
                self.expect("=")?;
                let rust = self.path()?;
                Ok(Item::Function(Function {
                    docs,
                    signature,
                    rust,
                }))
            }
            "import" => {
                if !self.eat_word("fn") {
                    return self.fail("`fn`");
                }
                let signature = self.signature(false)?;
                self.expect("=")?;
                let rust = self.path()?;
                Ok(Item::Import(Function {
                    docs,
                    signature,
                    rust,
                }))
            }
            "start" => {
                self.expect("=")?;
                Ok(Item::Start(self.path()?))
            }
            "record" => {
                let (name, rust) = self.declared()?;
                let fields = self.block(true, Self::field)?;
                Ok(Item::Record(Record {
                    docs,
                    name,
                    rust,
                    fields,
                }))
            }
            "enum" | "error" => {
                let (name, rust) = self.declared()?;
                let variants = self.block(true, Self::variant)?;
                let enumeration = Enumeration {
                    docs,
                    name,
                    rust,
                    variants,
                };
                Ok(if word == "enum" {
                    Item::Enum(enumeration)
                } else {
                    Item::Error(enumeration)
                })
            }
            "object" => {
                let (name, rust) = self.declared()?;
                let members = self.block(false, Self::member)?;
                Ok(Item::Object(Object {
                    docs,
                    name,
                    rust,
                    members,
                }))
            }
            "callback" => {
                let (name, rust) = self.declared()?;
                let methods = self.block(false, |p| {
                    let docs = p.docs();
                    if !p.eat_word("fn") {
                        return p.fail("`fn`");
                    }
                    Ok((docs, p.signature(false)?))
                })?;
                Ok(Item::Callback(Callback {
                    docs,
                    name,
                    rust,
                    methods,
                }))
            }
            other => Err(Diagnostic::new(
                self.file,
                word_pos,
                format!(
                    "unknown declaration `{other}`; expected one of `{}`",
                    DECLARATIONS.join("`, `")
                ),
            )),
        }
    }

    /// `Name = rust::Path`
    fn declared(&mut self) -> Parse<(Name, Name)> {
        let name = self.name("a name")?;
        self.expect("=")?;
        Ok((name, self.path()?))
    }

    fn ty(&mut self) -> Parse<Type> {
        let pos = self.pos();
        let mut ty = if self.eat("[") {
            let element = self.ty()?;
            self.expect("]")?;
            Type {
                kind: TypeKind::List(Box::new(element)),
                pos,
            }
        } else {
            let name = self.name("a type")?;
            Type {
                kind: TypeKind::Named(name.text),
                pos,
            }
        };
        while self.eat("?") {
            ty = Type {
                kind: TypeKind::Optional(Box::new(ty)),
                pos,
            };
        }
        Ok(ty)
    }

    fn field(&mut self) -> Parse<Field> {
        let docs = self.docs();
        let name = self.name("a name")?;
        self.expect(":")?;
        Ok(Field {
            docs,
            name,
            ty: self.ty()?,
        })
    }

    fn variant(&mut self) -> Parse<Variant> {
        let docs = self.docs();
        let name = self.name("a variant name")?;
        if self.at_symbol("(") {
            let fields = self.tuple_fields()?;
            return Ok(Variant {
                docs,
                name,
                fields,
                tuple: true,
            });
        }
        let fields = if self.at_symbol("{") {
            self.block(true, Self::field)?
        } else {
            Vec::new()
        };
        Ok(Variant {
            docs,
            name,
            fields,
            tuple: false,
        })
    }

    /// `(A, B)`: the fields of a tuple variant, named by their position.
    fn tuple_fields(&mut self) -> Parse<Vec<Field>> {
        self.expect("(")?;
        let mut fields = Vec::new();
        while !self.at_symbol(")") {
            let pos = self.pos();
            let ty = self.ty()?;
            let name = Name {
                text: format!("field{}", fields.len()),
                pos,
            };
            fields.push(Field {
                docs: String::new(),
                name,
                ty,
            });
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        Ok(fields)
    }

    /// `name(params) -> T throws Error`, after the keyword. Methods of objects
    /// start their parameters with `self`.
    fn signature(&mut self, takes_self: bool) -> Parse<Signature> {
        let name = self.name("a name")?;
        self.expect("(")?;
        if takes_self {
            if !self.eat_word("self") {
                return self.fail("`self`");
            }
            if !self.at_symbol(")") {
                self.expect(",")?;
            }
        }
        let mut params = Vec::new();
        while !self.at_symbol(")") {
            params.push(self.field()?);
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        let returns = if self.eat("->") {
            Some(self.ty()?)
        } else {
            None
        };
        let throws = if self.eat_word("throws") {
            Some(self.name("the name of an error")?)
        } else {
            None
        };
        Ok(Signature {
            name,
            takes_self,
            params,
            returns,
            throws,
        })
    }

    fn rust_name(&mut self) -> Parse<Option<Name>> {
        if self.eat("=") {
            Ok(Some(self.name("a Rust name")?))
        } else {
            Ok(None)
        }
    }

    fn member(&mut self) -> Parse<Member> {
        let docs = self.docs();
        if self.eat_word("constructor") {
            let signature = self.signature(false)?;
            let rust = self.rust_name()?;
            Ok(Member::Constructor {
                docs,
                signature,
                rust,
            })
        } else if self.eat_word("fn") {
            let signature = self.signature(true)?;
            let rust = self.rust_name()?;
            Ok(Member::Method {
                docs,
                signature,
                rust,
            })
        } else if self.eat_word("get") {
            let name = self.name("a name")?;
            self.expect(":")?;
            let ty = self.ty()?;
            let rust = self.rust_name()?;
            Ok(Member::Getter {
                docs,
                name,
                ty,
                rust,
            })
        } else {
            self.fail("`constructor`, `fn` or `get`")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(source: &str) -> Vec<Item> {
        let (items, errors) = parse("t.bind", source);
        assert!(errors.is_empty(), "{errors:?}");
        items
    }

    fn errors(source: &str) -> Vec<String> {
        let (_, errors) = parse("t.bind", source);
        errors.iter().map(|e| e.to_string()).collect()
    }

    #[test]
    fn a_function_with_its_docs_and_rust_path() {
        let items = items("/// Adds.\n/// Twice.\nfn add(a: u32, b: u32) -> u32 = core::add");
        let [Item::Function(f)] = &items[..] else {
            panic!("{items:?}")
        };
        assert_eq!(f.docs, "Adds.\nTwice.");
        assert_eq!(f.signature.name.text, "add");
        assert_eq!(f.signature.params.len(), 2);
        assert_eq!(f.rust.text, "core::add");
        assert!(f.signature.returns.is_some() && f.signature.throws.is_none());
    }

    #[test]
    fn every_kind_of_declaration_parses() {
        let items = items(
            "record P = c::P { x: f64, y: f64, }
             enum Mode = c::Mode { On, Off { since: u64 } }
             error Bad = c::Bad { Invalid { message: string } }
             object Store = c::Store {
                 constructor open(path: string) throws Bad
                 fn get(self, key: string) -> [u8]? throws Bad = fetch
                 get size: u64
             }
             callback Measure = c::Measure { fn width(text: string) -> f64 }
             import fn now() -> f64 = Date::now
             start = c::start
             fn run(p: P) throws Bad = c::run",
        );
        let words: Vec<_> = items.iter().map(Item::keyword).collect();
        assert_eq!(
            words,
            [
                "record", "enum", "error", "object", "callback", "import", "start", "fn"
            ]
        );
        let Item::Import(import) = &items[5] else {
            panic!("{items:?}")
        };
        assert_eq!(import.rust.text, "Date::now");
    }

    #[test]
    fn a_tuple_variant_has_fields_named_by_their_position() {
        let items = items("enum E = c::E { A, B(u8), C(string, [u8]?) }");
        let [Item::Enum(e)] = &items[..] else {
            panic!("{items:?}")
        };
        let tuple: Vec<_> = e.variants.iter().map(|v| v.tuple).collect();
        assert_eq!(tuple, [false, true, true]);
        let names: Vec<_> = e.variants[2]
            .fields
            .iter()
            .map(|f| &f.name.text[..])
            .collect();
        assert_eq!(names, ["field0", "field1"]);
    }

    #[test]
    fn errors_name_file_line_column_and_problem() {
        assert_eq!(
            errors("fn f(a u32) = x"),
            ["t.bind:1:8: expected `:`, found `u32`"]
        );
        assert_eq!(
            errors("\n  widget W = x { }"),
            [
                "t.bind:2:3: unknown declaration `widget`; expected one of `fn`, `import`, `start`, `record`, `enum`, `error`, `object`, `callback`"
            ]
        );
        assert_eq!(
            errors("/// Dangling"),
            ["t.bind:1:13: expected a declaration, found the end of the file"]
        );
    }

    #[test]
    fn several_errors_are_reported_at_once() {
        let found = errors(
            "fn a(x u32) = p
             record R = p::R { x: u32 y: u32 }
             fn ok() = p::ok
             record = p::S { }",
        );
        assert_eq!(found.len(), 3, "{found:?}");
    }

    #[test]
    fn parsing_resumes_at_the_next_declaration() {
        let (items, errors) = parse("t.bind", "fn broken(a u32) = p::x\nfn fine() = p::fine");
        assert_eq!(errors.len(), 1);
        assert_eq!(items.len(), 1);
    }
}
