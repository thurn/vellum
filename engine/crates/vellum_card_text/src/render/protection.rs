//! Protection abilities in words: "protection from red and from blue", "protection from mana
//! value 3 or greater", "protection from each of your opponents".

use super::Ctx;
use super::words::{colors_in_pair_order, list, plural, supertypes, types};
use crate::ability::Ability;
use crate::characteristics::{Colors, Subtype};
use crate::continuous::ChosenKind;
use crate::continuous::{Governed, Modification, Protection, SparedAuras};
use crate::effect::{Comparison, Objects, Players};
use crate::filter::{Filter, Stat, StatValue};
use crate::ids::Zone;

/// What a spell with at least one color is in Oracle text: "spells that are one or more
/// colors", "a spell that's one or more colors".
pub(super) const ONE_OR_MORE_COLORS: &str = "one or more colors";

/// Who says a protection: a static ability, which reads the color its permanent chose, or a
/// resolving effect, whose controller chooses one as it begins.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SaidBy {
    Static,
    Resolving,
}

impl Ctx {
    /// A protection ability ([CR 702.16g]): "“Protection from [quality A] and from [quality B]”
    /// is shorthand for “protection from [quality A]” and “protection from [quality B]”".
    ///
    /// [CR 702.16g]: https://yawgatog.com/resources/magic-rules/#R70216g
    pub(super) fn protection(&mut self, protection: Protection, by: SaidBy) -> String {
        let from = match protection {
            Protection::ColorWords(set) => {
                let set = set.read(&self.words);
                if set == Colors::ALL {
                    "each color".to_owned()
                } else {
                    let from: Vec<String> = colors_in_pair_order(set)
                        .iter()
                        .map(|c| format!("from {c}"))
                        .collect();
                    return format!("protection {}", list(&from, "and"));
                }
            }
            Protection::ChosenName => "the chosen card name".to_owned(),
            Protection::ChosenColor => match by {
                SaidBy::Static => "the chosen color".to_owned(),
                SaidBy::Resolving => "the color of your choice".to_owned(),
            },
            Protection::ColorlessOrChosenColor => {
                "colorless or from the color of your choice".to_owned()
            }
            Protection::From(Filter::Chosen(ChosenKind::CardType)) if by == SaidBy::Resolving => {
                "the card type of your choice".to_owned()
            }
            Protection::From(filter) => self.quality(filter),
            Protection::PermanentsCastThisTurn => "permanents that were cast this turn".to_owned(),
            Protection::ColorsOf(&objects @ Objects::All { .. }) => {
                format!("each color among {}", self.counted_objects(objects))
            }
            Protection::ColorsOf(Objects::Target(_)) => {
                "each of that permanent's colors".to_owned()
            }
            Protection::ColorsOf(&objects) => {
                format!("each of the colors of {}", self.objects(objects))
            }
            // The sentence about the Auras comes after ([`doesnt_remove`]).
            Protection::Sparing(protection, _) => return self.protection(*protection, by),
        };
        format!("protection from {from}")
    }

    /// "You have protection from the chosen card type" ([`Governed::PlayerProtection`]), of
    /// `who`.
    pub(super) fn player_protection(&mut self, from: Protection, who: &str) -> String {
        let have = if who == "you" { "have" } else { "has" };
        let protection = self.protection(from, SaidBy::Static);
        format!("{who} {have} {protection}")
    }

    /// "You and creatures you control have protection from the chosen card type.": your
    /// protection, and the same one that a static ability of the same paragraph gives a group
    /// of permanents.
    pub(super) fn you_and_permanents_protected(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (rule, layer) = before.rule().zip(ability.layer())?;
        let Governed::PlayerProtection(from) = rule.what else {
            return None;
        };
        let same = matches!(
            layer.modifications,
            [Modification::AddProtection(given)] if *given == from
        );
        if !same
            || rule.players != Players::You
            || before.condition().is_some()
            || layer.condition.is_some()
            || !matches!(layer.affected, Objects::All { .. })
        {
            return None;
        }
        let permanents = self.modified_objects(layer.affected);
        let protection = self.protection(from, SaidBy::Static);
        Some(format!("You and {permanents} have {protection}."))
    }

    /// The quality of [`Protection::From`]: "multicolored", "Goblins", "each of your opponents".
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "the definition check refuses protection from any other filter"
    )]
    fn quality(&mut self, filter: &Filter) -> String {
        match *filter {
            Filter::Any => "everything".to_owned(),
            Filter::Types(set) => {
                let names: Vec<String> = types(set).iter().map(|name| plural(name)).collect();
                list(&names, "and")
            }
            Filter::Supertypes(set) => list(&supertypes(set), "and"),
            Filter::SubtypeWord(word) => match word.read(&self.words) {
                // A spell type is no noun, and Oracle text prints it as it is.
                Subtype::Arcane => Subtype::Arcane.name().to_owned(),
                subtype => plural(subtype.name()),
            },
            Filter::ColorWords(set) => list(&colors_in_pair_order(set.read(&self.words)), "and"),
            Filter::Colorless => "colorless".to_owned(),
            Filter::Multicolored => "multicolored".to_owned(),
            Filter::All([Filter::Colored, Filter::Not(Filter::Multicolored)]) => {
                "monocolored".to_owned()
            }
            Filter::InZone(Zone::Stack) => "spells".to_owned(),
            Filter::All([Filter::InZone(Zone::Stack), Filter::Colored]) => {
                format!("spells that are {ONE_OR_MORE_COLORS}")
            }
            Filter::Whose(Players::EachOpponent) => "each of your opponents".to_owned(),
            Filter::Whose(Players::Chosen) => super::chosen::PLAYER.to_owned(),
            Filter::Chosen(ChosenKind::CardType) => "the chosen card type".to_owned(),
            Filter::Chosen(ChosenKind::CreatureType) => "the chosen type".to_owned(),
            Filter::Chosen(ChosenKind::Parity) => {
                "each mana value of the chosen quality".to_owned()
            }
            Filter::Not(Filter::ChosenNumberIs([Stat::ManaValue])) => {
                "each mana value other than the chosen number".to_owned()
            }
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp,
                value: StatValue::Number(n),
            } => match cmp {
                Comparison::AtLeast => format!("mana value {n} or greater"),
                Comparison::AtMost => format!("mana value {n} or less"),
                Comparison::Equal => format!("mana value {n}"),
                Comparison::MoreThan => format!("mana value greater than {n}"),
                Comparison::LessThan => format!("mana value less than {n}"),
                Comparison::Prime => "prime mana values".to_owned(),
            },
            other => self
                .noun(other, super::filters::Kind::Permanent)
                .plural(super::filters::Kind::Permanent),
        }
    }
}

/// "This effect doesn't remove this Aura", after the sentence of a static ability that gives
/// protection and says so.
pub(super) fn doesnt_remove(modifications: &[Modification]) -> Option<&'static str> {
    modifications.iter().find_map(|m| match m {
        Modification::AddProtection(Protection::Sparing(_, spared)) => Some(match spared {
            SparedAuras::This => "This effect doesn't remove this Aura",
            SparedAuras::All => "This effect doesn't remove Auras",
        }),
        _ => None,
    })
}
