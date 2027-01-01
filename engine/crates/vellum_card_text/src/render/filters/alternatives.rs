//! Alternatives that read as one phrase rather than a list of nouns: "with power or toughness 2
//! or less", "with a basic land type", "a green or white creature" and "an attacking or
//! blocking creature".

use super::names::stat_name;
use super::{Ctx, Kind, Noun, in_stack};
use crate::BasicLandTypes;
use crate::effect::{Comparison, Objects};
use crate::filter::{Filter, Stat, StatValue};
use crate::render::words::{colors, list, plural, with_article};

/// "Other": every object but this one.
const OTHER: Filter = Filter::Not(&Filter::OneOf(&Objects::This));

/// Whether "any of" `filters` is [`Filter::OUTLAW`].
pub(super) fn is_outlaw(filters: &[Filter]) -> bool {
    matches!(Filter::OUTLAW, Filter::AnyOf(outlaws) if outlaws == filters)
}

/// The keyword of a filter that asks for one ability by its name, which alternatives join in one
/// phrase.
fn ability_keyword(filter: Filter) -> Option<String> {
    let keyword = if filter == Filter::HasFlashback {
        "flashback"
    } else if filter == Filter::HasDisturb {
        "disturb"
    } else if filter == Filter::HasEmbalm {
        "embalm"
    } else if filter == Filter::HasEternalize {
        "eternalize"
    } else {
        return None;
    };
    Some(keyword.to_owned())
}

/// Whether `filter` says "other" among what else it says.
pub(super) fn leaves_out_this(filter: Filter) -> bool {
    matches!(filter, Filter::All(parts) if parts.contains(&OTHER))
}

/// Whether `filter` names a card type, subtype, or (possibly negated) supertype.
const fn is_typed_part(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Types(_)
            | Filter::SubtypeWord(_)
            | Filter::Supertypes(_)
            | Filter::Not(Filter::Supertypes(_))
    )
}

/// Whether `filter` is a controller or supertype qualifier that can be factored out of alternatives.
const fn is_shared_qualifier(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Whose(_)
            | Filter::Supertypes(_)
            | Filter::Not(Filter::Whose(_) | Filter::Supertypes(_))
    )
}

impl Ctx {
    /// One of several alternatives as a noun phrase of its own. An alternative that leaves out
    /// this object says "other": "another creature you control or a land you control".
    pub(super) fn alternative(&mut self, filter: Filter, kind: Kind) -> Noun {
        let Filter::All(parts) = filter else {
            return self.noun(filter, kind);
        };
        // "A creature you control or a creature spell you control".
        if kind == Kind::Permanent && in_stack(filter) {
            let mut noun = self.noun(filter, Kind::Spell);
            let mut words = vec![list(&noun.kinds, "or")];
            words.retain(|word| !word.is_empty());
            words.push("spell".to_owned());
            noun.kinds = vec![words.join(" ")];
            return noun;
        }
        if kind != Kind::Permanent || !leaves_out_this(filter) {
            return self.noun(filter, kind);
        }
        let mut noun = Noun::default();
        for &part in parts.iter().filter(|&&part| part != OTHER) {
            self.add(&mut noun, part, kind);
        }
        noun.adjectives.insert(0, "other".to_owned());
        noun
    }

    /// "Vampire or Wizard creature card you own": alternatives that differ only in a subtype,
    /// said before the card type and owner they share. Returns whether `filters` are such.
    fn add_differing_subtypes(&mut self, noun: &mut Noun, filters: &[Filter], kind: Kind) -> bool {
        let parts = |filter: Filter| {
            if let Filter::All(parts) = filter {
                parts.to_vec()
            } else {
                vec![filter]
            }
        };
        let Some((&first, others)) = filters.split_first() else {
            return false;
        };
        let shared: Vec<Filter> = (parts(first).into_iter())
            .filter(|part| others.iter().all(|&f| parts(f).contains(part)))
            .collect();
        if !shared.iter().any(|p| matches!(p, Filter::Types(_))) {
            return false;
        }
        let differing: Option<Vec<Filter>> = (filters.iter())
            .map(|&f| {
                let rest: Vec<Filter> = (parts(f).into_iter())
                    .filter(|p| !shared.contains(p))
                    .collect();
                match rest[..] {
                    [subtype @ Filter::SubtypeWord(_)] => Some(subtype),
                    _ => None,
                }
            })
            .collect();
        let Some(differing) = differing else {
            return false;
        };
        let mut kinds = Vec::new();
        for each in differing {
            let mut one = Noun::default();
            self.add(&mut one, each, kind);
            kinds.extend(one.kinds);
        }
        // The card type is the head noun, so the subtypes stand before it as adjectives.
        let (types, rest): (Vec<Filter>, Vec<Filter>) =
            (shared.into_iter()).partition(|part| matches!(part, Filter::Types(_)));
        for part in types {
            self.add(noun, part, kind);
        }
        noun.kind_or_adjective(kinds);
        for part in rest {
            self.add(noun, part, kind);
        }
        true
    }

    /// Adds what every alternative says once, and returns whether it could: "artifact or
    /// enchantment an opponent controls" where each alternative says who controls it, and
    /// "blue or red creature" and "Elf or Soldier creature" where each names the same type.
    pub(super) fn add_shared(&mut self, noun: &mut Noun, filters: &[Filter], kind: Kind) -> bool {
        let parts = |filter: Filter| {
            if let Filter::All(parts) = filter {
                parts.to_vec()
            } else {
                vec![filter]
            }
        };
        let Some((&first, others)) = filters.split_first() else {
            return false;
        };
        let in_all = |part: &Filter| others.iter().all(|&f| parts(f).contains(part));
        if self.add_differing_subtypes(noun, filters, kind) {
            return true;
        }
        let qualifiers: Vec<_> = parts(first)
            .into_iter()
            .filter(|part| is_shared_qualifier(part) && in_all(part))
            .collect();
        if !qualifiers.is_empty() {
            let rest: Vec<Vec<Filter>> = filters
                .iter()
                .map(|&f| {
                    parts(f)
                        .into_iter()
                        .filter(|p| !qualifiers.contains(p))
                        .collect()
                })
                .collect();
            if !rest
                .iter()
                .all(|r| !r.is_empty() && r.len() <= 2 && r.iter().all(is_typed_part))
            {
                return false;
            }
            let mut kinds = Vec::new();
            for each in &rest {
                let mut one = Noun::default();
                for &part in each {
                    self.add(&mut one, part, kind);
                }
                if let [_] = each.as_slice() {
                    kinds.extend(one.kinds);
                } else {
                    // The head noun ("card") is the whole phrase's.
                    kinds.push(one.singular(Kind::Permanent));
                }
            }
            noun.kind_or_adjective(kinds);
            noun.one_article = true;
            for qualifier in qualifiers {
                self.add(noun, qualifier, kind);
            }
            return true;
        }
        let shared = parts(first)
            .into_iter()
            .find(|p| matches!(p, Filter::Types(_)) && in_all(p));
        let Some(shared) = shared else {
            return false;
        };
        let mut said = Vec::new();
        for &filter in filters {
            let [one] = parts(filter)
                .into_iter()
                .filter(|&p| p != shared)
                .collect::<Vec<_>>()[..]
            else {
                return false;
            };
            said.push(one);
        }
        let mut words = Vec::new();
        for &each in &said {
            if let Filter::ColorWords(set) = each {
                words.extend(colors(set.read(&self.words)));
            } else if let Filter::SubtypeWord(word) = each {
                words.push(word.read(&self.words).name().to_owned());
            }
        }
        // All colors or all subtypes: "blue or red", never "blue or Elf".
        let colored = |f: &Filter| matches!(f, Filter::ColorWords(_));
        let subtyped = |f: &Filter| matches!(f, Filter::SubtypeWord(_));
        if !said.iter().all(colored) && !said.iter().all(subtyped) {
            return false;
        }
        noun.adjectives.push(list(&words, "or"));
        self.add(noun, shared, kind);
        true
    }

    /// "With mana value 2 or 3": alternatives that are all stats, said after the one noun they
    /// share. A noun for each would leave out the card type that stands beside them.
    fn add_stat_alternatives(&mut self, noun: &mut Noun, filters: &[Filter]) -> bool {
        let stats: Option<Vec<_>> = (filters.iter())
            .map(|&filter| match filter {
                Filter::Stat { stat, cmp, value } => Some((stat, cmp, value)),
                _ => None,
            })
            .collect();
        let Some(stats) = stats else {
            return false;
        };
        let Some(&(first, ..)) = stats.first() else {
            return false;
        };
        let numbers: Option<Vec<String>> = (stats.iter())
            .map(|&(stat, cmp, value)| match value {
                StatValue::Number(n) if stat == first && cmp == Comparison::Equal => {
                    Some(n.to_string())
                }
                _ => None,
            })
            .collect();
        if let Some(numbers) = numbers {
            noun.suffix(format!(
                "with {} {}",
                stat_name(first),
                list(&numbers, "or")
            ));
            return true;
        }
        // "With power 4 or greater or with toughness 4 or greater".
        let mut each = Noun::default();
        for (stat, cmp, value) in stats {
            self.add_stat(&mut each, stat, cmp, value);
        }
        let joined = |several: bool| {
            let said: Vec<String> = (each.suffixes.iter())
                .map(|suffix| suffix.text(several).to_owned())
                .collect();
            list(&said, "or")
        };
        noun.numbered_suffix(joined(false), joined(true));
        true
    }

    /// Adds the one phrase that `filters`, read as "any of", say together, and returns whether
    /// it did. Returns false for alternatives that are plain nouns.
    pub(super) fn add_special_alternatives(&mut self, noun: &mut Noun, filters: &[Filter]) -> bool {
        // "Land that is snow or could produce {C}": both qualities of the one noun.
        if let [Filter::Supertypes(word), Filter::CouldProduceColorless] = filters
            && *word == crate::Supertypes::SNOW
        {
            noun.suffix("that is snow or could produce {C}".to_owned());
            return true;
        }
        // "Outlaw" is a noun of its own (CR 700.12).
        if is_outlaw(filters) && !self.words.changes_subtypes() {
            noun.kind_or_adjective(vec!["outlaw".to_owned()]);
            noun.one_article = true;
            return true;
        }
        if let [first, second] = filters
            && let (Some((Comparison::AtMost, power)), Some((Comparison::AtMost, toughness))) =
                match first.stat_number(Stat::Power) {
                    Some(power) => (Some(power), second.stat_number(Stat::Toughness)),
                    None => (
                        second.stat_number(Stat::Power),
                        first.stat_number(Stat::Toughness),
                    ),
                }
            && power == toughness
        {
            noun.suffix(format!("with power or toughness {power} or less"));
            return true;
        }
        if let [first, second] = filters
            && let (Some((power_cmp, power)), Some((toughness_cmp, toughness))) =
                match first.stat_number(Stat::BasePower) {
                    Some(power) => (Some(power), second.stat_number(Stat::BaseToughness)),
                    None => (
                        second.stat_number(Stat::BasePower),
                        first.stat_number(Stat::BaseToughness),
                    ),
                }
            && power == toughness
            && power_cmp == toughness_cmp
        {
            let suffix = match power_cmp {
                Comparison::Equal => format!("with base power or toughness {power}"),
                Comparison::AtMost => format!("with base power or toughness {power} or less"),
                Comparison::AtLeast => format!("with base power or toughness {power} or greater"),
                Comparison::LessThan => format!("with base power or toughness less than {power}"),
                Comparison::MoreThan => {
                    format!("with base power or toughness greater than {power}")
                }
                Comparison::Prime => return false,
            };
            noun.suffix(suffix);
            return true;
        }
        if filters.len() == BasicLandTypes::SUBTYPES.len()
            && BasicLandTypes::SUBTYPES
                .iter()
                .all(|&(_, subtype)| filters.contains(&Filter::Subtype(subtype)))
            && !self.words.changes_subtypes()
        {
            noun.suffix("with a basic land type".to_owned());
            return true;
        }
        if self.add_token_or_subtype(noun, filters) || self.add_stat_alternatives(noun, filters) {
            return true;
        }
        // "A card with flashback or disturb", "a creature card with eternalize or embalm".
        if let Some(keywords) = (filters.iter().copied())
            .map(ability_keyword)
            .collect::<Option<Vec<_>>>()
            && !keywords.is_empty()
        {
            noun.suffix(format!("with {}", list(&keywords, "or")));
            return true;
        }
        // "A creature that attacked or blocked this turn".
        if filters == [Filter::AttackedThisTurn, Filter::BlockedThisTurn] {
            noun.suffix("that attacked or blocked this turn".to_owned());
            return true;
        }
        if let Some(roles) = super::combat::alternatives(filters) {
            noun.adjectives.push(roles.to_owned());
            return true;
        }
        // "A green or white creature": alternative colors are one adjective, in the order the
        // card lists them (Oracle text does not always put colors in WUBRG order).
        if let Some(each) = filters
            .iter()
            .map(|f| {
                if let Filter::ColorWords(set) = f {
                    Some(colors(set.read(&self.words)))
                } else {
                    None
                }
            })
            .collect::<Option<Vec<_>>>()
            && !each.is_empty()
        {
            let names: Vec<String> = each.into_iter().flatten().collect();
            noun.adjectives.push(list(&names, "or"));
            return true;
        }
        false
    }
    /// "That's a token or a Rabbit" and "that are Zombies and/or tokens".
    fn add_token_or_subtype(&self, noun: &mut Noun, filters: &[Filter]) -> bool {
        if let [Filter::Token, Filter::SubtypeWord(word)] = filters {
            let subtype = word.read(&self.words).name();
            noun.numbered_suffix(
                format!("that's a token or {}", with_article(subtype)),
                format!("that are tokens or {}", plural(subtype)),
            );
            return true;
        }
        if let [Filter::SubtypeWord(word), Filter::Token] = filters {
            let subtype = word.read(&self.words).name();
            noun.numbered_suffix(
                format!("that's {} and/or a token", with_article(subtype)),
                format!("that are {} and/or tokens", plural(subtype)),
            );
            return true;
        }
        false
    }
}

impl Noun {
    /// What any number is taken of: "land and/or legendary permanent cards", since a pick of
    /// several may hold both alternatives.
    pub(in crate::render) fn any_of_them(&self, kind: Kind) -> String {
        let several = self.plural(kind);
        if self.alternatives.is_empty() {
            return several;
        }
        // Only the "or" between the alternatives changes, not one that an alternative or what
        // they share says, as "mana value 3 or less" does.
        let joined = |joiner| self.alternatives_phrase(kind, |one| one.plural(kind), joiner);
        several.replacen(&joined("or"), &joined("and/or"), 1)
    }

    /// Several, whole alternatives joined too: "basic land cards and/or Town cards".
    pub(in crate::render) fn some_of_each(&self, kind: Kind) -> String {
        if self.alternatives.is_empty() {
            return self.phrase_joined(kind, true, "and/or");
        }
        let each: Vec<_> = (self.alternatives.iter())
            .map(|one| one.plural(kind))
            .collect();
        list(&each, "and/or")
    }
}
