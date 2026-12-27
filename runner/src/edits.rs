//! What kind of edit a change of a Lean file is, by its text: a file's commands are found by their first words, as somebody
//! who reads the diff would find them. It's a reading of the text and not Lean's own parse: a macro that makes declarations
//! counts as "notation, macro, variable, open or option", and so does every command this file doesn't know.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The kinds, the weakest first: a commit that makes several counts with its strongest.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// No `.lean` file, nor the project's setup.
    NoLean,
    /// Comments, doc strings, blank lines.
    Comment,
    /// A theorem's proof, its statement as it was; an `example`.
    Proof,
    /// A theorem or definition without an attribute that others look up.
    Added,
    /// Taken away, renamed, or moved to another namespace.
    Removed,
    /// A file is new or gone.
    Files,
    /// A definition's value, its type as it was.
    Definition,
    /// A theorem's statement or a definition's type.
    Statement,
    /// An instance, or a declaration with `@[simp]` or another attribute, added, changed or gone.
    Attribute,
    /// Everything else in a file that later commands see.
    Notation,
    /// What a file imports, or whether it's a `module`.
    Imports,
    /// The lakefile, the manifest or the toolchain.
    Setup,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::NoLean => "no Lean file",
            Kind::Comment => "comments alone",
            Kind::Proof => "a proof",
            Kind::Added => "a plain theorem or definition added",
            Kind::Removed => "a declaration removed or renamed",
            Kind::Files => "a file added or removed",
            Kind::Definition => "a definition's value",
            Kind::Statement => "a statement or type",
            Kind::Attribute => "an instance, `simp` or another attribute",
            Kind::Notation => "notation, macro, `variable`, `open` or an option",
            Kind::Imports => "imports",
            Kind::Setup => "the lakefile, manifest or toolchain",
        }
    }
}

/// A file's text without its comments; blank space inside strings stays.
fn without_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let (mut i, mut depth) = (0, 0usize);
    while i < b.len() {
        if depth > 0 {
            if b[i..].starts_with(b"-/") {
                depth -= 1;
                i += 2;
            } else if b[i..].starts_with(b"/-") {
                depth += 1;
                i += 2;
            } else {
                if b[i] == b'\n' {
                    out.push(b'\n');
                }
                i += 1;
            }
            continue;
        }
        if b[i..].starts_with(b"/-") {
            depth = 1;
            i += 2;
        } else if b[i..].starts_with(b"--") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i] == b'"' {
            let start = i;
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            out.extend_from_slice(&b[start..i]);
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

const MODIFIERS: &[&str] =
    &["private", "protected", "public", "noncomputable", "unsafe", "partial", "nonrec", "meta", "scoped", "local"];

const DECLARATIONS: &[&str] = &[
    "theorem", "lemma", "def", "abbrev", "instance", "structure", "class", "inductive", "coinductive", "example", "axiom",
    "opaque", "alias", "irreducible_def",
];

const COMMANDS: &[&str] = &[
    "section", "end", "namespace", "open", "variable", "variables", "universe", "universes", "attribute", "export", "import",
    "macro", "macro_rules", "syntax", "declare_syntax_cat", "elab", "elab_rules", "notation", "notation3", "infix", "infixl",
    "infixr", "prefix", "postfix", "set_option", "initialize", "builtin_initialize", "run_cmd", "run_meta", "run_elab", "deriving",
    "mutual", "add_decl_doc", "library_note", "suppress_compilation", "simproc", "simproc_decl", "dsimproc", "omit", "include",
    "recall", "unseal", "seal", "assert_not_exists", "assert_no_cycle", "module", "prelude", "unif_hint", "compile_inductive",
    "compile_def", "grind_pattern", "binder_predicate", "proof_wanted", "theorem_wanted", "lemma_wanted",
];

/// Attributes that say something of the declaration alone: nobody looks a declaration up by them.
fn is_by_name(attribute: &str) -> bool {
    const BY_NAME: &[&str] = &[
        "deprecated", "stacks", "nolint", "wikidata", "kerodon", "inline", "noinline", "expose", "no_expose", "macro_inline",
        "always_inline", "inherit_doc", "category", "AMS", "informal", "blueprint", "simps_projections", "implicit_reducible",
        "to_additiveexisting", "specialize", "nospecialize", "implemented_by", "extern", "export",
    ];
    BY_NAME.iter().any(|b| attribute.starts_with(b))
}

fn first_word(line: &str) -> &str {
    let end = line.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(line.len());
    &line[..end]
}

fn starts_a_command(line: &str) -> bool {
    if line.starts_with("@[") || line.starts_with('#') {
        return true;
    }
    let w = first_word(line);
    MODIFIERS.contains(&w) || DECLARATIONS.contains(&w) || COMMANDS.contains(&w) || w.starts_with("register_") || w.starts_with("declare_")
}

/// The attributes and modifiers that a command begins with, and what's behind them.
fn head(command: &str) -> (Vec<String>, String, &str) {
    let (mut attributes, mut modifiers) = (vec![], vec![]);
    let mut rest = command.trim_start();
    loop {
        if let Some(r) = rest.strip_prefix("@[") {
            let (mut depth, mut end, mut from) = (1, r.len(), 0);
            for (i, c) in r.char_indices() {
                match c {
                    '[' | '(' | '{' => depth += 1,
                    ']' | ')' | '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i;
                            break;
                        }
                    }
                    ',' if depth == 1 => {
                        attributes.push(squeezed(&r[from..i]));
                        from = i + 1;
                    }
                    _ => {}
                }
            }
            attributes.push(squeezed(&r[from.min(end)..end]));
            rest = r.get(end + 1..).unwrap_or("").trim_start();
            continue;
        }
        let w = first_word(rest);
        if MODIFIERS.contains(&w) && rest.len() > w.len() {
            modifiers.push(w);
            rest = rest[w.len()..].trim_start();
            continue;
        }
        return (attributes, modifiers.join(" "), rest);
    }
}

/// The text without any blank space: how it's broken into lines doesn't count.
fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

/// A declaration's statement (or type), and its proof or value: cut at the first `:=`, `where` or line that begins with `|`
/// outside of all brackets.
fn cut(text: &str) -> (&str, &str) {
    let mut depth = 0i32;
    let mut line_start = false;
    let mut before = '\n';
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '⦃' | '⟨' => depth += 1,
            ')' | ']' | '}' | '⦄' | '⟩' => depth -= 1,
            _ if depth <= 0 => {
                let rest = &text[i..];
                let word_ends = |n: usize| !rest[n..].chars().next().is_some_and(|d| d.is_alphanumeric() || d == '_' || d == '\'');
                if rest.starts_with(":=") || (rest.starts_with("where") && before.is_whitespace() && word_ends(5)) || (c == '|' && line_start) {
                    return (&text[..i], rest);
                }
            }
            _ => {}
        }
        if c == '\n' {
            line_start = true;
        } else if !c.is_whitespace() {
            line_start = false;
        }
        before = c;
    }
    (text, "")
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Declaration {
    word: String,
    /// The attributes that others look the declaration up by.
    looked_up: Vec<String>,
    other_attributes: Vec<String>,
    modifiers: String,
    statement: String,
    body: String,
}

impl Declaration {
    fn is_theorem(&self) -> bool {
        matches!(self.word.as_str(), "theorem" | "lemma")
    }
    fn is_looked_up(&self) -> bool {
        self.word == "instance" || !self.looked_up.is_empty()
    }
}

#[derive(Default)]
struct File {
    imports: BTreeSet<String>,
    declarations: BTreeMap<String, Vec<Declaration>>,
    /// All other commands, in order.
    others: Vec<String>,
    whole: String,
}

fn read(text: &str) -> File {
    let text = without_comments(text);
    let mut commands: Vec<String> = vec![];
    for line in text.lines() {
        // A line with nothing but attributes and modifiers belongs to the command below it.
        let open = commands.last().is_some_and(|c| {
            let rest = head(c).2.trim();
            rest.is_empty() || MODIFIERS.contains(&rest)
        });
        if starts_a_command(line) && !open || commands.is_empty() {
            commands.push(line.to_string());
        } else if let Some(c) = commands.last_mut() {
            c.push('\n');
            c.push_str(line);
        }
    }
    let mut f = File { whole: squeezed(&text), ..File::default() };
    let mut spaces: Vec<String> = vec![];
    for c in &commands {
        let (attributes, modifiers, rest) = head(c);
        let word = first_word(rest);
        let after = &rest[word.len()..];
        let words: Vec<&str> = after.split_whitespace().collect();
        match word {
            "" => {}
            "module" | "prelude" | "import" => {
                f.imports.insert(format!("{modifiers} {word} {}", words.join(" ")));
            }
            "namespace" => {
                spaces.push(words.first().copied().unwrap_or("").to_string());
                f.others.push(squeezed(c));
            }
            "section" => {
                spaces.push(String::new());
                f.others.push(squeezed(c));
            }
            "end" => {
                spaces.pop();
            }
            w if DECLARATIONS.contains(&w) => {
                let mut after = after.trim_start();
                if w == "class" && (after.starts_with("inductive ") || after.starts_with("abbrev ")) {
                    after = after[first_word(after).len()..].trim_start();
                }
                if after.starts_with("(priority") {
                    after = after.find(')').map_or("", |i| after[i + 1..].trim_start());
                }
                let end = after.find(|c: char| c.is_whitespace() || "([{:⦃".contains(c)).unwrap_or(after.len());
                let (statement, body) = cut(&after[end..]);
                let path: Vec<&str> = spaces.iter().map(String::as_str).filter(|s| !s.is_empty()).chain([&after[..end]]).collect();
                let (other_attributes, looked_up) = attributes.into_iter().filter(|a| !a.is_empty()).partition(|a| is_by_name(a));
                f.declarations.entry(path.join(".")).or_default().push(Declaration {
                    word: w.to_string(),
                    looked_up,
                    other_attributes,
                    modifiers,
                    statement: squeezed(statement),
                    body: squeezed(body),
                });
            }
            _ => f.others.push(squeezed(c)),
        }
    }
    f
}

/// What the change from one text of a file to another is.
pub fn kinds(before: &str, after: &str) -> BTreeSet<Kind> {
    let (a, b) = (read(before), read(after));
    let mut out = BTreeSet::new();
    if a.whole == b.whole {
        out.insert(Kind::Comment);
        return out;
    }
    if a.imports != b.imports {
        out.insert(Kind::Imports);
    }
    if a.others != b.others {
        out.insert(Kind::Notation);
    }
    let names: BTreeSet<&String> = a.declarations.keys().chain(b.declarations.keys()).collect();
    for name in names {
        let none = vec![];
        let (x, y) = (a.declarations.get(name).unwrap_or(&none), b.declarations.get(name).unwrap_or(&none));
        let gone: Vec<&Declaration> = x.iter().filter(|d| !y.contains(d)).collect();
        let new: Vec<&Declaration> = y.iter().filter(|d| !x.contains(d)).collect();
        for (p, q) in gone.iter().zip(&new) {
            out.insert(if p.word == "example" && q.word == "example" {
                Kind::Proof
            } else if p.looked_up != q.looked_up || (p.is_looked_up() || q.is_looked_up()) && !(p.is_theorem() && q.is_theorem() && p.statement == q.statement) {
                Kind::Attribute
            } else if p.statement != q.statement || p.word != q.word || p.modifiers != q.modifiers {
                Kind::Statement
            } else if p.is_theorem() {
                Kind::Proof
            } else if p.body != q.body {
                Kind::Definition
            } else {
                Kind::Comment
            });
        }
        for d in gone.iter().skip(new.len()) {
            out.insert(if d.word == "example" {
                Kind::Proof
            } else if d.is_looked_up() {
                Kind::Attribute
            } else {
                Kind::Removed
            });
        }
        for d in new.iter().skip(gone.len()) {
            out.insert(if d.word == "example" {
                Kind::Proof
            } else if d.is_looked_up() {
                Kind::Attribute
            } else {
                Kind::Added
            });
        }
    }
    if out.is_empty() {
        // The same commands in another order.
        out.insert(Kind::Notation);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(before: &str, after: &str) -> Vec<Kind> {
        kinds(before, after).into_iter().collect()
    }

    const FILE: &str = "module\npublic import A.B\n/-! about -/\nnamespace N\nopen Nat in\n/-- doc -/\n@[simp, stacks 01AB]\ntheorem t (h : a = b) :\n    b = a := by\n  exact h.symm\n\ndef f (n : Nat) : Nat := n + 1\n\ntheorem u : f 1 = 2 := rfl\nend N\n";

    #[test]
    fn an_edit_is_what_it_changes() {
        assert_eq!(one(FILE, &FILE.replace("about", "about all")), [Kind::Comment]);
        assert_eq!(one(FILE, &FILE.replace("= a := by", "= a :=\n    by")), [Kind::Comment]);
        assert_eq!(one(FILE, &FILE.replace("exact h.symm", "simp [h]")), [Kind::Proof]);
        assert_eq!(one(FILE, &FILE.replace("f 1 = 2 := rfl", "f 1 = 2 := by decide")), [Kind::Proof]);
        assert_eq!(one(FILE, &FILE.replace("n + 1", "1 + n")), [Kind::Definition]);
        assert_eq!(one(FILE, &FILE.replace("f 1 = 2", "f 2 = 3")), [Kind::Statement]);
        assert_eq!(one(FILE, &FILE.replace("@[simp, stacks 01AB]\n", "")), [Kind::Attribute]);
        assert_eq!(one(FILE, &FILE.replace("01AB", "01AC")), [Kind::Proof]);
        assert_eq!(one(FILE, &FILE.replace("theorem u", "theorem v")), [Kind::Added, Kind::Removed]);
        assert_eq!(one(FILE, &FILE.replace("end N", "theorem v : True := trivial\nend N")), [Kind::Added]);
        assert_eq!(one(FILE, &FILE.replace("end N", "instance : Inhabited N := ⟨1⟩\nend N")), [Kind::Attribute]);
        assert_eq!(one(FILE, &FILE.replace("open Nat", "open Nat Int")), [Kind::Notation]);
        assert_eq!(one(FILE, &FILE.replace("import A.B", "import A.C")), [Kind::Imports]);
        assert_eq!(one(FILE, &FILE.replace("module\n", "")), [Kind::Imports]);
    }

    #[test]
    fn a_statement_ends_outside_of_brackets() {
        assert_eq!(cut(" (x : Nat := 3) : x = x := rfl").1, ":= rfl");
        assert_eq!(cut(" : Nat → Nat\n  | 0 => 1\n  | n => n").1, "| 0 => 1\n  | n => n");
        assert_eq!(cut(" : Foo where\n  a := 1").1, "where\n  a := 1");
        assert_eq!(cut(" : {x | x = 1} = s").1, "");
    }

    #[test]
    fn the_strongest_kind_is_the_last() {
        assert!(Kind::Setup > Kind::Imports && Kind::Statement > Kind::Proof && Kind::Proof > Kind::Comment);
    }
}
