//! The printed faces of one token name that a crate's cards make, and the constant that names
//! each one.
//!
//! The card store can hold printings of one token name that differ, as Penumbra Wurm's black
//! 6/6 Wurm with trample and Roar of the Wurm's green 6/6 Wurm do. When the printings a crate's
//! cards link agree, the crate has one constant, `printed::token::<NAME>`. When they differ,
//! it has one constant per distinct face, `<NAME>_<SUFFIX>`, where the suffix spells the
//! characteristics that tell the faces apart, in this order and only as far as needed to make
//! them unique: colors (`W`, `U`, `B`, `R`, `G`, or `C` for none), power and toughness (`6_6`),
//! then the type line without "Token" (`ARTIFACT_CREATURE_SOLDIER`). A printed face holds no
//! keyword (a card file adds a token's keywords itself), so two printings that differ only in
//! keywords are one face. A file that still spells the bare constant where they differ gets the
//! face its own card makes, as long as the files spelling it agree. Python's `phase_draft.build.token_constant` spells the same suffix.

use std::path::PathBuf;

use vellum_card_store::TokenLink;

use crate::Printed;
use crate::generate::constant_of_used;
use crate::names::{camel, constant};
use crate::printed::{Subtypes, token_face};
use crate::store::Record;

/// One distinct printed face of a token name.
pub struct Variant {
    /// The constant of `printed::token::`: the bare `<NAME>` when it is the name's only face,
    /// else `<NAME>_<SUFFIX>`.
    pub constant: String,
    /// The constant of the generated `Token` type, the camel spelling of `constant`.
    pub camel: String,
    /// The face's source, and its back's if the token transforms.
    pub source: String,
    pub back: Option<String>,
    /// The Scryfall ids of the printings that have this face.
    pub ids: Vec<String>,
}

/// The distinct faces of the token `name` among `records`, in the order they first appear,
/// each with its constant ([`Variant`]).
///
/// # Errors
///
/// When a record's face is none the engine can hold, `records` is empty, or two faces differ
/// in neither colors, power and toughness nor type line.
pub fn variants(
    name: &str,
    records: &[Record],
    subtypes: &Subtypes,
) -> Result<Vec<Variant>, String> {
    let bare = constant(name)?;
    let mut found: Vec<(Variant, [String; 3])> = Vec::new();
    for record in records {
        let (source, back) = token_face(record, name, subtypes)?;
        if let Some((variant, _)) = found
            .iter_mut()
            .find(|(v, _)| v.source == source && v.back == back)
        {
            variant.ids.push(record.scryfall_id.clone());
            continue;
        }
        let variant = Variant {
            constant: bare.clone(),
            camel: camel(name)?,
            source,
            back,
            ids: vec![record.scryfall_id.clone()],
        };
        found.push((variant, parts(record, name)?));
    }
    match found.len() {
        0 => return Err(format!("{name}: no record in the card store")),
        1 => return Ok(found.into_iter().map(|(v, _)| v).collect()),
        _ => {}
    }
    for depth in 1..=3 {
        let suffixes: Vec<String> = found
            .iter()
            .map(|(_, parts)| {
                let used: Vec<&str> = parts[..depth]
                    .iter()
                    .map(String::as_str)
                    .filter(|p| !p.is_empty())
                    .collect();
                used.join("_")
            })
            .collect();
        let mut sorted = suffixes.clone();
        sorted.sort_unstable();
        sorted.dedup();
        if sorted.len() < suffixes.len() {
            continue;
        }
        let mut out = Vec::new();
        for ((mut variant, _), suffix) in found.into_iter().zip(suffixes) {
            variant.constant = format!("{bare}_{suffix}");
            variant.camel = camel(&variant.constant)?;
            out.push(variant);
        }
        let mut camels: Vec<&str> = out.iter().map(|v| v.camel.as_str()).collect();
        camels.sort_unstable();
        camels.dedup();
        if camels.len() < out.len() {
            return Err(format!(
                "{name}: two printings' constants are spelled alike as Token:: constants"
            ));
        }
        return Ok(out);
    }
    Err(format!(
        "{name}: printings differ in more than colors, power and toughness, and type line, \
         so no suffix tells them apart"
    ))
}

/// The three parts a suffix can spell, in order: the colors, the power and toughness, and the
/// type line without "Token", of the face of `record` named `name` (or its front).
fn parts(record: &Record, name: &str) -> Result<[String; 3], String> {
    let face = record
        .faces
        .iter()
        .find(|face| face.name == name)
        .or_else(|| record.faces.first())
        .ok_or_else(|| format!("{}: no faces", record.name))?;
    let colors = face.color_indicator.as_ref().unwrap_or(&face.colors);
    let mut letters: String = ["W", "U", "B", "R", "G"]
        .into_iter()
        .filter(|c| colors.iter().any(|have| have == c))
        .collect();
    if letters.is_empty() {
        letters.push('C');
    }
    let strength = match (&face.power, &face.toughness) {
        (Some(power), Some(toughness)) => format!("{}_{}", stat(power), stat(toughness)),
        _ => String::new(),
    };
    let line = face.type_line.trim();
    let line = line.strip_prefix("Token").unwrap_or(line).trim();
    let types = if line.is_empty() {
        String::new()
    } else {
        constant(line)?
    };
    Ok([letters, strength, types])
}

/// A power or toughness as a constant can spell it: its letters and digits, with `*` as `X`.
fn stat(value: &str) -> String {
    let spelled: String = value
        .chars()
        .map(|c| if c == '*' { 'X' } else { c })
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase();
    if spelled.is_empty() {
        "X".into()
    } else {
        spelled
    }
}

/// A token constant a file uses.
pub(crate) struct UsedToken {
    /// The constant as written, after `printed::token::` or `Token::`.
    pub(crate) written: String,
    /// Whether it was written as `Token::<Camel>`.
    pub(crate) camel: bool,
    pub(crate) path: PathBuf,
    /// The tokens the file's own card makes (or, for a shared module, the cards its
    /// `// Token printings as made by:` lines name): a suffixed constant must name one.
    pub(crate) own: Vec<TokenLink>,
}

/// The constants of one token face in the `printed` module: its `printed::token::` and
/// `Token::` constants and its source, and its back's if it transforms.
pub(crate) struct TokenOut {
    pub(crate) constant: String,
    pub(crate) camel: String,
    pub(crate) source: String,
    pub(crate) back: Option<String>,
}

impl Printed<'_> {
    /// The face a file's token constant names: the bare constant of a token name, or a
    /// suffixed one ([`crate::tokens`]) that the file's own card makes.
    pub(crate) fn resolve(&self, used: &UsedToken) -> Result<TokenOut, String> {
        let prefix = if used.camel {
            "Token::"
        } else {
            "printed::token::"
        };
        let at = |e: String| format!("{}: {e}", used.path.display());
        let bare = if used.camel {
            constant_of_used(&used.written, prefix, |c| {
                self.store
                    .tokens_by_constant(c)
                    .map(|(name, _)| name.to_string())
            })
        } else {
            self.store
                .tokens_by_constant(&used.written)
                .map(|_| used.written.clone())
        };
        let bare_error = match bare {
            Ok(spelled) => return self.token(&spelled).map_err(at),
            Err(e) => e,
        };
        let linked = |l: &&TokenLink| {
            let spelled = if used.camel {
                camel(&l.name)
            } else {
                constant(&l.name)
            };
            spelled.is_ok_and(|s| {
                used.written.starts_with(&s)
                    && (used.camel || used.written[s.len()..].starts_with('_'))
            })
        };
        let mut names: Vec<&str> = self
            .links
            .iter()
            .chain(&self.group_links)
            .filter(linked)
            .map(|l| l.name.as_str())
            .collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            for variant in self.variants(name).map_err(at)? {
                let spelled = if used.camel {
                    &variant.camel
                } else {
                    &variant.constant
                };
                if *spelled != used.written {
                    continue;
                }
                let made = used
                    .own
                    .iter()
                    .any(|l| l.name == name && variant.ids.contains(&l.scryfall_id));
                if !made {
                    return Err(at(format!(
                        "{prefix}{}: this file's card makes no {name} with that face; \
                         a file names a printing of a token its own card links",
                        used.written
                    )));
                }
                return Ok(TokenOut {
                    constant: variant.constant,
                    camel: variant.camel,
                    source: variant.source,
                    back: variant.back,
                });
            }
        }
        Err(at(bare_error))
    }

    /// The distinct faces of the token `name` that the crate's cards, with files or not,
    /// link, each with its constant ([`crate::tokens::variants`]); every printing in the
    /// store when they link none.
    fn variants(&self, name: &str) -> Result<Vec<Variant>, String> {
        let records = self.store.tokens_named(name);
        let linked: Vec<Record> = records
            .iter()
            .filter(|r| {
                self.links
                    .iter()
                    .chain(&self.group_links)
                    .any(|l| l.name == name && l.scryfall_id == r.scryfall_id)
            })
            .cloned()
            .collect();
        let chosen = if linked.is_empty() { records } else { linked };
        variants(name, &chosen, self.subtypes)
    }

    /// The face of the bare token constant `printed::token::<spelled>`: the one face that the
    /// cards of the files spelling it link, or else that the crate's cards with files link, or
    /// else the store's records of that name, which must agree. When they differ, a file names
    /// one with a suffixed constant. A file that names a suffixed constant, or none, has no
    /// say, so adding it cannot change or break another file's bare constant.
    pub(crate) fn token(&self, spelled: &str) -> Result<TokenOut, String> {
        let (name, records) = self.store.tokens_by_constant(spelled)?;
        let camel_name = camel(name)?;
        // The links of each file that spells the bare constant, to the tokens of this name.
        let users: Vec<Vec<&TokenLink>> = self
            .tokens
            .iter()
            .filter(|used| {
                used.written
                    == if used.camel {
                        camel_name.as_str()
                    } else {
                        spelled
                    }
            })
            .map(|used| used.own.iter().filter(|l| l.name == name).collect())
            .collect();
        // A shared module links no token of its own, so the whole crate decides for it.
        let links: Vec<&TokenLink> = if users.is_empty() || users.iter().any(Vec::is_empty) {
            self.links.iter().filter(|l| l.name == name).collect()
        } else {
            users.concat()
        };
        let linked: Vec<&Record> = records
            .iter()
            .filter(|r| links.iter().any(|l| l.scryfall_id == r.scryfall_id))
            .collect();
        let chosen = if linked.is_empty() {
            records.iter().collect()
        } else {
            linked
        };
        let mut sources = Vec::new();
        for record in chosen {
            sources.push(token_face(record, name, self.subtypes)?);
        }
        sources.sort_unstable();
        sources.dedup();
        match &sources[..] {
            [(source, back)] => Ok(TokenOut {
                constant: spelled.to_string(),
                camel: camel(name)?,
                source: source.clone(),
                back: back.clone(),
            }),
            [] => Err(format!("{name}: no record in the card store")),
            _ => {
                let named: Vec<String> = self
                    .variants(name)?
                    .iter()
                    .map(|v| format!("printed::token::{} (Token::{})", v.constant, v.camel))
                    .collect();
                Err(format!(
                    "printed::token::{spelled}: the printings of {name} differ; name the one \
                     the file's card makes: {}",
                    named.join(", ")
                ))
            }
        }
    }
}
