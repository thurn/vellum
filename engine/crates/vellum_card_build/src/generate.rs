//! The sources the build scripts write to `OUT_DIR`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::catalogs::Catalogs;
use crate::complete::{self, Group, Keywords, complete_from_store};
use crate::deck_cards::{self, DeckCards};
use crate::files::{CardFile, card_files, set_crates};
use crate::first_printed;
use crate::names::{camel, constant, constant_of_camel};
use crate::printed::{Subtypes, faces, shape_source};
use crate::relocate::{relative, watch_location};
use crate::store::{Record, Store};
use crate::tokens::{TokenOut, UsedToken};
use vellum_card_store::TokenLink;

/// The constants `text` reads from a module: each `<module>::<CONSTANT>`, where `module` is
/// `names::` or `printed::token::`.
pub(crate) fn constants_used<'a>(text: &'a str, module: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices(module) {
        let rest = &text[at + module.len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(rest.len());
        if end > 0 {
            found.push(&rest[..end]);
        }
    }
    found
}

/// The CamelCase constants `text` reads from a generated type: each `<prefix><Camel>`, where
/// `prefix` is `Card::`, `Printed::` or `Token::` and no letter, digit or underscore comes before
/// it.
pub(crate) fn camels_used<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices(prefix) {
        let before = text[..at].chars().next_back();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':') {
            continue;
        }
        let rest = &text[at + prefix.len()..];
        let end = rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        if rest.starts_with(|c: char| c.is_ascii_uppercase()) {
            found.push(&rest[..end]);
        }
    }
    found
}

/// The `names` constant a `Card::<used>` or `Token::<used>` in a file means, checked to spell
/// back to `used`: `name_of` looks the constant up.
pub(crate) fn constant_of_used(
    used: &str,
    prefix: &str,
    name_of: impl Fn(&str) -> Result<String, String>,
) -> Result<String, String> {
    let spelled = constant_of_camel(used);
    let name = name_of(&spelled).map_err(|e| format!("{prefix}{used}: {e}"))?;
    if camel(&name)? != used {
        return Err(format!(
            "{prefix}{used}: the card store's {name:?} is spelled {prefix}{}",
            camel(&name)?
        ));
    }
    Ok(spelled)
}

/// A generated type's associated constants: `pub struct <ty>;` with a constant for each
/// `(camel, value)`, which CamelCase lets card files write like an enum's variants.
fn associated_source(
    doc: &str,
    ty: &str,
    value_type: &str,
    constants: &[(String, String)],
) -> String {
    let mut out = format!(
        "{doc}
#[derive(Clone, Copy, Debug)]
pub struct {ty};

         #[allow(non_upper_case_globals)]
impl {ty} {{
"
    );
    for (camel, value) in constants {
        writeln!(out, "    pub const {camel}: {value_type} = {value};").unwrap();
    }
    out.push_str(
        "}
",
    );
    out
}

/// The builder calls that would type a printed characteristic of a face in a card file, which
/// its `printed` constant holds instead.
const TYPED: [&str; 10] = [
    ".cost(",
    ".supertypes(",
    ".types(",
    ".subtypes(",
    ".colors(",
    ".power_toughness(",
    ".loyalty(",
    ".loyalty_x(",
    ".defense(",
    ".named(",
];

/// The first printed characteristic `text`, a card file or a shared module, types by hand.
pub fn typed_characteristic(text: &str) -> Option<&'static str> {
    TYPED.into_iter().find(|call| text.contains(call))
}

/// The start of a shared module's line naming a card whose linked token printings it uses
/// ([`Printed::file`]).
const TOKENS_MADE_BY: &str = "// Token printings as made by:";

/// What a crate's card files and shared modules start their faces from: the faces of the
/// crate's own cards, by name, and the tokens they define.
pub struct Printed<'a> {
    pub store: &'a Store,
    pub subtypes: &'a Subtypes,
    /// The `(constant, camel, source)` of each face, in order.
    faces: Vec<(String, String, String)>,
    /// The source of each non-single shape, keyed by the name of its front face.
    shapes: Vec<(String, String)>,
    /// The tokens the crate's cards make, as their records link them.
    pub(crate) links: Vec<TokenLink>,
    /// The tokens every card first printed in the crate's sets makes, whether or not it has a
    /// file: what decides whether a token name's constants are suffixed ([`crate::tokens`]),
    /// so that a file's constant does not change as other cards gain files.
    pub(crate) group_links: Vec<TokenLink>,
    /// The `printed::token::` and `Token::` constants its files use.
    pub(crate) tokens: Vec<UsedToken>,
}

impl<'a> Printed<'a> {
    pub fn new(store: &'a Store, subtypes: &'a Subtypes) -> Self {
        Self {
            store,
            subtypes,
            faces: Vec::new(),
            shapes: Vec::new(),
            links: Vec::new(),
            group_links: Vec::new(),
            tokens: Vec::new(),
        }
    }

    /// Notes the tokens every card first printed in `sets` makes.
    fn group(&mut self, sets: &[String]) -> Result<(), String> {
        for name in self.store.first_printed_in(sets) {
            self.group_links.extend(self.store.card(name)?.tokens);
        }
        Ok(())
    }

    /// Adds the faces of `record`, a card with a file in the crate, and the tokens it makes.
    fn card(&mut self, record: &Record) -> Result<(), String> {
        if let Some(shape) = shape_source(record) {
            let front = record
                .faces
                .first()
                .ok_or_else(|| format!("{} has no faces", record.name))?;
            self.shapes.push((camel(&front.name)?, shape));
        }
        for (name, source) in faces(record, self.subtypes)? {
            let (spelled, camel) = (constant(&name)?, camel(&name)?);
            // Several cards may print one face alike, as cards that prepare the same spell do, and
            // share its constant. Faces that differ would need a constant each.
            if let Some((_, _, other)) = self.faces.iter().find(|(c, _, _)| *c == spelled) {
                if *other == source {
                    continue;
                }
                return Err(format!("two faces of this crate give Printed::{spelled}"));
            }
            self.faces.push((spelled, camel, source));
        }
        self.links.extend(record.tokens.iter().cloned());
        Ok(())
    }

    /// Reads a file of the crate: refuses a typed characteristic and notes the tokens it
    /// uses. `own` is the tokens the file's card makes, none for a shared module. A shared
    /// module whose token has printings that differ chooses one with a line
    /// `// Token printings as made by: <card name>`, which takes the tokens that card's record
    /// links, as a card file's own record does.
    fn file(&mut self, path: &Path, text: &str, own: &[TokenLink]) -> Result<(), String> {
        if let Some(call) = typed_characteristic(text) {
            return Err(format!(
                "{}: a printed characteristic is typed by hand ({call}...): the face starts \
                 from its `Printed::` constant, which the card store generates",
                path.display()
            ));
        }
        let mut own = own.to_vec();
        for line in text.lines() {
            if let Some(name) = line.trim().strip_prefix(TOKENS_MADE_BY) {
                let record = self
                    .store
                    .card(name.trim())
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                self.links.extend(record.tokens.iter().cloned());
                own.extend(record.tokens);
            }
        }
        let used = constants_used(text, "printed::token::")
            .into_iter()
            .map(|c| (c, false))
            .chain(camels_used(text, "Token::").into_iter().map(|c| (c, true)));
        for (written, camel) in used {
            self.tokens.push(UsedToken {
                written: written.to_string(),
                camel,
                path: path.to_path_buf(),
                own: own.clone(),
            });
        }
        Ok(())
    }

    /// The `printed` module.
    fn source(&self) -> Result<String, String> {
        let mut out = String::from(
            "/// The printed characteristics of the tokens this crate's files define, generated \
             from the\n/// card store: where each token's face starts. A card's faces are \
             [`Printed`]'s.\n\
             pub mod printed {\n",
        );
        out.push_str("    pub mod token {\n");
        let (mut tokens, mut backs) = (Vec::new(), Vec::new());
        let mut written: Vec<String> = Vec::new();
        for used in &self.tokens {
            let TokenOut {
                constant: spelled,
                camel,
                source,
                back,
            } = self.resolve(used)?;
            if written.contains(&spelled) {
                continue;
            }
            writeln!(
                out,
                "        pub const {spelled}: vellum_card::Face = {source};"
            )
            .unwrap();
            tokens.push((camel.clone(), format!("printed::token::{spelled}")));
            if let Some(back) = back {
                writeln!(
                    out,
                    "        pub const {spelled}_BACK: vellum_card::Face = {back};"
                )
                .unwrap();
                backs.push((camel, format!("printed::token::{spelled}_BACK")));
            }
            written.push(spelled);
        }
        out.push_str("    }\n}\n\n");
        // A face has one constant: the compiler evaluates each it is given, used or not.
        let faces: Vec<(String, String)> = self
            .faces
            .iter()
            .map(|(_, camel, source)| (camel.clone(), source.clone()))
            .collect();
        out.push_str(&associated_source(
            "/// Each face's printed characteristics, as `Printed::CardName`: where a\n\
             /// card file starts the face.",
            "Printed",
            "vellum_card::Face",
            &faces,
        ));
        out.push('\n');
        out.push_str(&associated_source(
            "/// Each card's shape where it differs from the default of one face.",
            "PrintedShape",
            "vellum_card::definition::Shape",
            &self.shapes,
        ));
        out.push('\n');
        out.push_str(&associated_source(
            "/// The printed characteristics of the tokens this crate's files define, as\n\
             /// `Token::Clue`.",
            "Token",
            "vellum_card::Face",
            &tokens,
        ));
        out.push('\n');
        out.push_str(&associated_source(
            "/// The back faces of the transforming double-faced tokens this crate's files define,\n\
             /// as `TokenBack::IncubatorToken`, the face `Token::IncubatorToken` transforms into.",
            "TokenBack",
            "vellum_card::Face",
            &backs,
        ));
        Ok(out)
    }
}

/// A `names` module's constants, in order.
fn constants_source(constants: &BTreeMap<String, String>, indent: &str) -> String {
    let mut out = String::new();
    for (constant, name) in constants {
        writeln!(out, "{indent}pub const {constant}: &str = {name:?};").unwrap();
    }
    out
}

/// Whether a card file declares a scenario module on its own line.
pub(crate) fn has_scenarios(text: &str) -> bool {
    text.lines().any(|line| {
        line.split_once('{').is_some_and(|(declaration, _)| {
            declaration
                .split_whitespace()
                .eq(["pub", "mod", "scenarios"])
        })
    })
}

/// A set crate's source: the shared modules its files reach by `crate::`, the constants they
/// use, a module for each set directory with one for each file in it, and the crate's tables
/// in the files' order. `from_out` is the crate's directory as the written file reaches it, a
/// relative path so that a target directory copied to another checkout compiles that
/// checkout's files.
///
/// The tables are statics, not consts. Rust evaluates a const again in every crate that reads
/// it, so with const tables the registry evaluated every card's scenarios a second time, on one
/// thread after all the set crates had finished: at 50,000 cards that was 85 s and 5.9 GiB of a
/// 145 s cold check (the scale rehearsal, `just scale`). A static is evaluated once, in its own
/// crate, and the registry reads it.
///
/// It also writes `STORE_CARDS`: a definition for each card first printed in one of `group`'s
/// sets that is complete from the store and has no file ([`complete`]), in a module `store`.
///
/// # Errors
///
/// When a file is no card of its set in the store, uses a constant that spells no card or
/// token, or types a printed characteristic, or a face's characteristics are none the engine
/// can hold.
pub fn set_crate_source(
    crate_dir: &Path,
    from_out: &str,
    group: &Group,
    printed: &mut Printed,
) -> Result<String, String> {
    set_crate_source_for_files(&card_files(crate_dir), from_out, group, printed)
}

/// The source of a crate's `FirstPrinted` type, for the codes its files name, and how the prelude
/// names it. A crate that names no expansion has no such type.
fn first_printed_source(
    store: &Store,
    first_printed: &BTreeSet<String>,
) -> Result<(String, &'static str), String> {
    if first_printed.is_empty() {
        return Ok((String::new(), ""));
    }
    let source = associated_source(
        "/// The names first printed in an expansion, as `FirstPrinted::Hml`: those its\n\
         /// card files ask for.",
        "FirstPrinted",
        "&vellum_card::definition::SetCode",
        &first_printed::constants(store, first_printed)?,
    );
    Ok((format!("{source}\n"), "FirstPrinted, "))
}

fn set_crate_source_for_files(
    files: &[CardFile],
    from_out: &str,
    group: &Group,
    printed: &mut Printed,
) -> Result<String, String> {
    let store = printed.store;
    printed.group(group.sets)?;
    // The names its files read from the `names` module.
    let mut used_names = BTreeMap::new();
    let mut tree = String::new();
    let mut cards = String::new();
    let mut scenarios = String::new();
    let mut open: Option<&str> = None;
    let mut written = Vec::new();
    // The `Card` constants: the files' own cards and every other card they name.
    let mut card_names = BTreeMap::new();
    // The expansions its files ask the names of.
    let mut first_printed = BTreeSet::new();
    for file in files {
        let name = store.in_set(&file.set, &file.module)?;
        written.push(name);
        let text = std::fs::read_to_string(&file.path)
            .map_err(|e| format!("{}: {e}", file.path.display()))?;
        let record = store.card(name)?;
        printed.card(&record)?;
        printed.file(&file.path, &text, &record.tokens)?;
        for used in constants_used(&text, "names::") {
            if !used_names.contains_key(used) {
                let named = store
                    .by_constant(used)
                    .map_err(|e| format!("{}: {e}", file.path.display()))?;
                used_names.insert(used.to_string(), named.to_string());
            }
        }
        for used in camels_used(&text, "Card::") {
            let spelled =
                constant_of_used(used, "Card::", |c| store.by_constant(c).map(str::to_string))
                    .map_err(|e| format!("{}: {e}", file.path.display()))?;
            card_names.insert(camel(store.by_constant(&spelled)?)?, spelled);
        }
        first_printed.extend(
            camels_used(&text, "FirstPrinted::")
                .into_iter()
                .map(str::to_owned),
        );
        if open != Some(&file.set) {
            if open.is_some() {
                tree.push_str("}\n");
            }
            // A card file's header is the card as printed, so a name such as `MacCready` or a
            // word of its text cannot be put in backticks, which `doc_markdown` asks for.
            writeln!(tree, "#[allow(clippy::doc_markdown)]").unwrap();
            // An inline module's path is the directory its file modules are read from.
            writeln!(tree, "#[path = {:?}]", format!("{from_out}/{}", file.set)).unwrap();
            writeln!(tree, "pub mod {} {{", file.set).unwrap();
            open = Some(&file.set);
        }
        let (set, module) = (&file.set, &file.module);
        writeln!(tree, "    pub mod {module};").unwrap();
        writeln!(cards, "    &{set}::{module}::CARD,").unwrap();
        let cases = if has_scenarios(&text) {
            format!("{set}::{module}::scenarios::SCENARIOS")
        } else {
            "&[]".to_owned()
        };
        writeln!(scenarios, "    ({name:?}, {cases}),").unwrap();
        card_names.insert(camel(name)?, constant(name)?);
    }
    if open.is_some() {
        tree.push_str("}\n");
    }
    let (from_store, store_cards) = store_cards(group, &written, printed)?;
    let card_names: Vec<(String, String)> = card_names
        .into_iter()
        .map(|(camel, spelled)| Ok((camel, format!("{:?}", store.by_constant(&spelled)?))))
        .collect::<Result<_, String>>()?;
    let card_type = associated_source(
        "/// The card names this crate's files use, as `Card::CardName`: its own cards' and\n\
         /// the other cards' its files name.",
        "Card",
        "&str",
        &card_names,
    );
    let (first_type, first_use) = first_printed_source(store, &first_printed)?;
    Ok(format!(
        "// Generated by vellum_card_build from this crate's directories and the card store.\n\n\
         pub use vellum_card_shared::{{Prop, designations, props, tokens}};\n\n\
         /// What a card file uses, `use crate::prelude::*;`: the vocabulary, this crate's\n\
         /// names and printed faces, and with the `scenarios` feature the scenario builder.\n\
         pub mod prelude {{\n    \
         pub use super::{{Card, {first_use}Printed, PrintedShape, Prop, Token, TokenBack}};\n    \
         pub use vellum_card::prelude::*;\n    \
         #[cfg(feature = \"scenarios\")]\n    \
         pub use vellum_scenario_types::prelude::*;\n}}\n\n\
         /// The card names this crate's files read from this module instead of from `Card`.\n\
         pub mod names {{\n{}}}\n\n\
         {card_type}\n\
         {first_type}\
         {}\n\
         {tree}\n\
         /// This crate's cards, by set and file.\n\
         pub static CARDS: [&vellum_card::CardDef; {count}] = [\n{cards}];\n\n\
         // The definition check of each card, which only Clippy compiles: it takes a quarter\n\
         // of a build's time, and a build finds nothing that Clippy does not.\n\
         {}\n\
         /// Each card's scenarios, by its name, in the order of `CARDS`.\n\
         #[cfg(feature = \"scenarios\")]\n\
         pub static SCENARIOS: [(&str, &[vellum_scenario_types::Scenario]); {count}] = [\n{scenarios}];\n\n\
         {from_store}\
         /// The cards of this crate's sets complete from the card store, which have no file.\n\
         pub static STORE_CARDS: [&vellum_card::CardDef; {store_count}] = [\n{store_cards}];\n",
        constants_source(&used_names, "    "),
        printed.source()?,
        definition_checks(&cards),
        count = files.len(),
        store_count = store_cards.lines().count(),
    ))
}

/// The definition check of the card in the static `card`, a constant that only Clippy compiles.
fn definition_check(card: &str) -> String {
    format!("#[cfg(clippy)]\nconst _: () = {card}.assert_well_formed();")
}

/// The definition check of each entry of `table`, the lines of a set crate's `CARDS`.
fn definition_checks(table: &str) -> String {
    let cards = table
        .lines()
        .filter_map(|line| line.trim().strip_prefix('&'));
    cards
        .map(|card| definition_check(card.trim_end_matches(',')) + "\n")
        .collect()
}

/// The `store` module of a set crate and the entries of its `STORE_CARDS`: a definition for
/// each card of `group`'s sets complete from the store that is not among `written`, the cards
/// with files. Adds each card's face to `printed`.
fn store_cards(
    group: &Group,
    written: &[&str],
    printed: &mut Printed,
) -> Result<(String, String), String> {
    let store = printed.store;
    let (mut statics, mut table) = (String::new(), String::new());
    for name in store.first_printed_in(group.sets) {
        if written.contains(&name) || group.only.is_some_and(|only| !only.has(name)) {
            continue;
        }
        let record = store.card(name)?;
        // A face the engine cannot hold, such as a power that is no number, needs a file.
        let Some(keywords) = complete_from_store(&record, group.keywords)
            .filter(|_| faces(&record, printed.subtypes).is_ok())
        else {
            continue;
        };
        let own = constant(name)?;
        printed.card(&record)?;
        let face = complete::face_source(&camel(name)?, &keywords);
        writeln!(
            statics,
            "    pub static {own}: vellum_card::CardDef = {face}.card();\n{}",
            definition_check(&own)
        )
        .unwrap();
        writeln!(table, "    &store::{own},").unwrap();
    }
    if statics.is_empty() {
        return Ok((String::new(), table));
    }
    let module = format!(
        "/// The definitions of the cards of this crate's sets complete from the card store: each\n\
         /// its printed face with its keywords (`vellum_card_build`'s `complete`).\n\
         pub mod store {{\n    use super::Printed;\n\n{statics}}}\n\n"
    );
    Ok((module, table))
}

/// The shared crate's `printed` module: the tokens its modules in `dir` define.
///
/// # Errors
///
/// As [`Printed`]: a typed characteristic, or a token the store cannot settle.
pub fn shared_source(dir: &Path, printed: &mut Printed) -> Result<String, String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .collect();
    paths.sort();
    for path in paths {
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        printed.file(&path, &text, &[])?;
    }
    printed.source()
}

/// The registry's tables: their parts, one per set crate in the given order.
pub fn registry_source(crates: &[String]) -> String {
    let list = |table: &str| -> String {
        let mut out = String::new();
        for name in crates {
            writeln!(out, "    &{name}::{table},").unwrap();
        }
        out
    };
    format!(
        "// Generated by vellum_card_build from the set crates under engine/cards.\n\n\
         /// Each set crate's cards, in the crates' order.\n\
         const SET_CARDS: &[&[&vellum_card::CardDef]] = &[\n{}];\n\n\
         /// Each set crate's scenarios by card name, in the crates' order.\n\
         #[cfg(feature = \"scenarios\")]\n\
         const SET_SCENARIOS: &[&[(&str, &[vellum_scenario_types::Scenario])]] = &[\n{}];\n\n\
         /// Each set crate's cards complete from the card store, in the crates' order.\n\
         const SET_STORE_CARDS: &[&[&vellum_card::CardDef]] = &[\n{}];\n",
        list("CARDS"),
        list("SCENARIOS"),
        list("STORE_CARDS"),
    )
}

/// `vellum_card_names`' `names` module: a constant for each name the card store answers to, a
/// card's own or an alias such as a double-faced card's front face, as a card file's own
/// constant spells it. A constant two names would share is left out, as
/// [`Store::by_constant`] refuses it.
///
/// It names every card in the store rather than only those with a file, because the module
/// must not change when a card file does. Cargo reruns a build script when a file it watches
/// changes and then recompiles every crate that depends on that crate, even when the script
/// writes the same source again. Listing the card files would make this crate watch
/// `engine/cards`, so a comment edit in one card file would recompile the search, the session
/// and every crate above them. The store changes only when `just cards` rebuilds it.
pub fn names_source(store: &Store) -> String {
    let constants: BTreeMap<String, String> = store
        .unambiguous()
        .map(|(module, name)| (module.to_ascii_uppercase(), name.to_string()))
        .collect();
    let mut out = String::from("// Generated by vellum_card_build from the card store.\n\n");
    out.push_str(&constants_source(&constants, ""));
    out
}

/// A path of the environment Cargo gives a build script.
pub(crate) fn env_path(variable: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(variable).unwrap_or_else(|| panic!("{variable} is not set")))
}

/// Updates `OUT_DIR/<file>` if the generated bytes differ, or fails the build with the error.
pub(crate) fn write_out(file: &str, source: Result<String, String>) {
    let source = source.unwrap_or_else(|error| panic!("{error}"));
    let path = env_path("OUT_DIR").join(file);
    write_if_changed(&path, source.as_bytes())
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

pub(crate) fn write_if_changed(path: &Path, source: &[u8]) -> io::Result<()> {
    match fs::read(path) {
        Ok(existing) if existing == source => return Ok(()),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::write(path, source)
}

/// The repository's root and its card store, from a crate two directories under `engine/`,
/// telling Cargo to run the script again when the store changes. Cargo keeps a relative path
/// by the crate's directory, so a target directory copied to another checkout watches that
/// checkout's files.
fn repository(manifest_dir: &Path) -> (PathBuf, Result<Store, String>) {
    let root = manifest_dir.join("../../..");
    println!("cargo:rerun-if-changed=../../../data/card-store.tsv");
    let store = Store::read(&root.join("data/card-store.tsv"));
    (root, store)
}

/// The subtypes the engine has, from the catalogs under `root`, telling Cargo to run the
/// script again when they change.
fn subtypes(root: &Path) -> Result<Subtypes, String> {
    Ok(Subtypes::of_catalogs(&Catalogs::read(root)?))
}

/// A set crate's whole build script: writes `OUT_DIR/cards.rs`, which the crate's `lib.rs`
/// includes, and runs again when anything in the crate changes. A build with `--cfg=deck_cards`
/// writes only the cards the decklists need ([`DeckCards`]) and runs again when one of those
/// changes.
///
/// # Panics
///
/// With what is wrong, failing the build: [`set_crate_source`]'s errors.
pub fn set_crate() {
    let crate_dir = env_path("CARGO_MANIFEST_DIR");
    println!("cargo:rerun-if-changed=../../../data/set-groups.json");
    let (root, store) = repository(&crate_dir);
    let mut files = card_files(&crate_dir);
    let only = std::env::var_os(deck_cards::VARIABLE).map(|_| {
        let store = store.as_ref().unwrap_or_else(|error| panic!("{error}"));
        DeckCards::read(&root, store).unwrap_or_else(|error| panic!("{error}"))
    });
    if let Some(only) = &only {
        files.retain(|file| only.has_file(&file.path));
        for path in only.sources(&root) {
            println!("cargo:rerun-if-changed={}", relative(&crate_dir, &path));
        }
    } else {
        // The directory scan finds new files, but a reused build can miss removals when
        // the remaining files are all older than its output. Watch each emitted module's
        // source as well, so its absence invalidates the script. Use paths relative to
        // the manifest so the watches work when the target directory is copied.
        println!("cargo:rerun-if-changed=.");
        for file in &files {
            println!("cargo:rerun-if-changed={}/{}.rs", file.set, file.module);
        }
    }
    let out_dir = env_path("OUT_DIR");
    watch_location(&out_dir, &crate_dir);
    let from_out = relative(&out_dir, &crate_dir);
    let name = crate_dir
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned());
    let source = store.and_then(|store| {
        let subtypes = subtypes(&root)?;
        let groups = root.join("data/set-groups.json");
        let groups =
            std::fs::read_to_string(&groups).map_err(|e| format!("{}: {e}", groups.display()))?;
        let sets = complete::group_sets(&groups, &name)?;
        let keywords = Keywords::read(&root)?;
        let group = Group {
            sets: &sets,
            keywords: &keywords,
            only: only.as_ref(),
        };
        set_crate_source_for_files(
            &files,
            &from_out,
            &group,
            &mut Printed::new(&store, &subtypes),
        )
    });
    write_out("cards.rs", source);
}

/// The shared crate's whole build script: writes `OUT_DIR/printed.rs`, the printed
/// characteristics of the tokens its modules define.
///
/// # Panics
///
/// With what is wrong, failing the build: [`shared_source`]'s errors.
pub fn shared() {
    let crate_dir = env_path("CARGO_MANIFEST_DIR");
    println!("cargo:rerun-if-changed=src");
    let (root, store) = repository(&crate_dir);
    let source = store.and_then(|store| {
        let subtypes = subtypes(&root)?;
        shared_source(&crate_dir.join("src"), &mut Printed::new(&store, &subtypes))
    });
    write_out("printed.rs", source);
}

// `card crates` uses set-groups.json to assign sets to crates. Watching `src` also covers
// the first shortcut file before the `src/shortcuts` directory exists.
pub(crate) const REGISTRY_WATCH_DIRECTIVES: [&str; 3] = [
    "cargo:rerun-if-changed=../../../data/set-groups.json",
    "cargo:rerun-if-changed=../../../data/supplements.json",
    "cargo:rerun-if-changed=src",
];

/// The registry's build script writes `OUT_DIR/tables.rs` and `OUT_DIR/shortcuts.rs` from
/// the set crates and `src/shortcuts/`. A set membership change or a change to the
/// registry's own sources reruns it.
///
/// # Panics
///
/// When the registry's manifest does not depend on a set crate or pass on its
/// `scenarios` feature.
pub fn registry() {
    let manifest_dir = env_path("CARGO_MANIFEST_DIR");
    let cards_dir = manifest_dir.join("../../cards");
    for directive in REGISTRY_WATCH_DIRECTIVES {
        println!("{directive}");
    }
    let crates: Vec<_> = set_crates(&cards_dir)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let manifest = std::fs::read_to_string(manifest_dir.join("Cargo.toml")).expect("a manifest");
    for name in &crates {
        assert!(
            manifest.contains(&format!("\n{name} = "))
                && manifest.contains(&format!("\"{name}/scenarios\"")),
            "engine/cards/{name} is a new set crate: add it to the dependencies of vellum_cards' \
             Cargo.toml and to its `scenarios` feature"
        );
    }
    write_out("tables.rs", Ok(registry_source(&crates)));
    let out_dir = env_path("OUT_DIR");
    watch_location(&out_dir, &manifest_dir);
    let shortcuts =
        crate::shortcuts::shortcuts_source(&manifest_dir.join("src/shortcuts"), &out_dir);
    write_out("shortcuts.rs", shortcuts);
    let sheets = crate::sheets::sheets_source(&manifest_dir.join("src/sheets"), &out_dir);
    write_out("sheets.rs", sheets);
    let supplements = manifest_dir.join("../../../data/supplements.json");
    let attractions = crate::attractions::attractions_source(&supplements);
    write_out("attractions.rs", attractions);
}

/// `vellum_card_names`' whole build script: writes `OUT_DIR/names.rs` ([`names_source`]) and
/// `OUT_DIR/families.rs` from the crate's `families` directory
/// ([`families_source`](crate::families::families_source)), and runs again only when the card
/// store or a family's file changes.
///
/// # Panics
///
/// When the store or a family's file cannot be read, or a family names a card with no constant.
pub fn card_names() {
    let crate_dir = env_path("CARGO_MANIFEST_DIR");
    let (_, store) = repository(&crate_dir);
    let store = store.unwrap_or_else(|error| panic!("{error}"));
    write_out("names.rs", Ok(names_source(&store)));
    // Cargo scans a watched directory for any change, so a new family's file reruns this.
    println!("cargo:rerun-if-changed=families");
    let constants: BTreeMap<&str, String> = store
        .unambiguous()
        .map(|(module, name)| (name, module.to_ascii_uppercase()))
        .collect();
    let families = crate::families::read(&crate_dir.join("families"))
        .and_then(|families| crate::families::families_source(&families, &constants));
    write_out("families.rs", families);
}
