//! Protection abilities in words: "protection from red and from blue", "protection from mana
//! value 3 or greater", "protection from each of your opponents".

use super::Ctx;
use super::filters::Kind;
use super::words::{colors_in_pair_order, duration_suffix, list, plural, supertypes, types};
use crate::ability::Ability;
use crate::characteristics::{Colors, Keywords, Subtype};
use crate::continuous::ChosenKind;
use crate::continuous::{
    Duration, Governed, Modification, PlayerRules, Protection, Replaced, Rewrite, RuleChange,
    SparedAuras,
};
use crate::effect::{Comparison, Effect, Objects, Players};
use crate::filter::{Filter, Stat, StatValue};
use crate::ids::Zone;
use crate::words::ColorWords;

/// What a spell with at least one color is in Oracle text: "spells that are one or more
/// colors", "a spell that's one or more colors".
pub(super) const ONE_OR_MORE_COLORS: &str = "one or more colors";

/// What a static ability that gives a group of permanents hexproof does to each.
const GIVES_HEXPROOF: &[Modification] = &[Modification::AddKeywords(Keywords::HEXPROOF)];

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
            Protection::SourceChosenColor => "the chosen color".to_owned(),
            Protection::OutsideCommanderIdentity => {
                "each color that's not in your commander's color identity".to_owned()
            }
            Protection::ChosenColor => match by {
                SaidBy::Static if self.chooses_color_as_attached() => {
                    "the last chosen color".to_owned()
                }
                SaidBy::Static => "the chosen color".to_owned(),
                // "Choose a color. ... gain protection from the chosen color".
                SaidBy::Resolving if self.chose == Some(crate::ChosenKind::Color) => {
                    "the chosen color".to_owned()
                }
                SaidBy::Resolving => "the color of your choice".to_owned(),
            },
            Protection::ColorlessOrChosenColor => {
                "colorless or from the color of your choice".to_owned()
            }
            Protection::ArtifactOrChosenColor => {
                "artifacts or from the color of your choice".to_owned()
            }
            Protection::From(Filter::Chosen(ChosenKind::CardType)) if by == SaidBy::Resolving => {
                "the card type of your choice".to_owned()
            }
            Protection::From(_) if protection.targeted_player().is_some() => {
                "that player".to_owned()
            }
            Protection::From(filter) => self.quality(filter),
            Protection::PermanentsCastThisTurn => "permanents that were cast this turn".to_owned(),
            Protection::ColorsOf(&objects @ Objects::All { .. }) => {
                format!("each color among {}", self.counted_objects(objects))
            }
            Protection::ColorsOf(Objects::Those) => "each of its colors".to_owned(),
            Protection::ColorsOf(Objects::Target(_)) => {
                "each of that permanent's colors".to_owned()
            }
            Protection::ColorsOf(&objects) => {
                format!("each of the colors of {}", self.objects(objects))
            }
            Protection::CardTypesOf(&objects) => {
                format!("each of {}'s card types", self.same_name_as(objects))
            }
            Protection::ManaValuesOf(&objects) => {
                format!("each mana value among {}", self.counted_objects(objects))
            }
            // The sentence about the Auras comes after ([`doesnt_remove`]).
            Protection::Sparing(protection, _) => return self.protection(*protection, by),
        };
        format!("protection from {from}")
    }

    /// "Loses protection from black" ([`crate::Modification::LoseProtectionFrom`]).
    pub(super) fn loses_protection_from(&mut self, colors: ColorWords, plural: bool) -> String {
        let lose = if plural { "lose" } else { "loses" };
        let protection = self.protection(Protection::ColorWords(colors), SaidBy::Resolving);
        format!("{lose} {protection}")
    }

    /// "You have protection from the chosen card type" ([`Governed::PlayerProtection`]), of
    /// `who`.
    pub(super) fn player_protection(&mut self, from: Protection, who: &str) -> String {
        let have = if who == "you" { "have" } else { "has" };
        let protection = self.protection(from, SaidBy::Static);
        format!("{who} {have} {protection}")
    }

    /// "You gain protection from the color of your choice until end of turn": of a resolving effect.
    pub(super) fn gained_protection(
        &mut self,
        rule: &RuleChange,
        duration: Duration,
    ) -> Option<String> {
        let Governed::PlayerProtection(from) = rule.what else {
            return None;
        };
        let who = self.player(rule.players);
        let gain = if who == "you" { "gain" } else { "gains" };
        let protection = self.protection(from, SaidBy::Resolving);
        let suffix = duration_suffix(duration, &self.this);
        Some(format!("{who} {gain} {protection}{suffix}"))
    }

    /// "You and each permanent you control gain protection from the color of your choice until end
    /// of turn": the change to the player and the one to the permanents share one color.
    pub(super) fn gain_protection_together(
        &mut self,
        first: &Effect,
        second: &Effect,
    ) -> Option<String> {
        let Effect::ChangeRule {
            rule:
                RuleChange {
                    players: Players::You,
                    what: Governed::PlayerProtection(from),
                    ..
                },
            duration,
        } = *first
        else {
            return None;
        };
        let Effect::Modify {
            objects,
            modifications: [Modification::AddProtection(given)],
            duration: as_long,
        } = *second
        else {
            return None;
        };
        if given != from || duration != as_long {
            return None;
        }
        let protection = self.protection(*from, SaidBy::Resolving);
        // "You and target permanent you control each gain protection from the chosen player."
        if matches!(objects, Objects::Target(_)) {
            let permanent = self.objects(objects);
            let suffix = duration_suffix(duration, &self.this);
            return Some(format!(
                "you and {permanent} each gain {protection}{suffix}"
            ));
        }
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        else {
            return None;
        };
        // "Until your next turn, you and planeswalkers you control gain protection from that
        // player."
        if from.targeted_player().is_some() && duration == Duration::UntilYourNextTurn {
            let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            return Some(format!(
                "until your next turn, you and {permanents} gain {protection}"
            ));
        }
        let permanent = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        let suffix = duration_suffix(duration, &self.this);
        Some(format!(
            "you and each {permanent} gain {protection}{suffix}"
        ))
    }

    /// Whether the face has its controller choose a color each time it becomes attached, so that the
    /// color is "the last chosen" one (Sanctuary Blade).
    fn chooses_color_as_attached(&self) -> bool {
        self.face.is_some_and(|face| {
            (face.abilities.iter())
                .filter_map(Ability::replacement)
                .any(|replacement| {
                    matches!(replacement.replaces, Replaced::ThisAttaches(_))
                        && matches!(replacement.rewrite, Rewrite::Choose(ChosenKind::Color, _))
                })
        })
    }

    /// "You and creatures you control have protection from the chosen card type." and "You and
    /// Humans you control have hexproof.": your protection or hexproof, and the same one that a
    /// static ability of the same paragraph gives a group of permanents.
    pub(super) fn you_and_permanents_protected(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (rule, layer) = before.rule().zip(ability.layer())?;
        let hexproof = matches!(rule.what, Governed::Player(PlayerRules::HEXPROOF));
        let same = if let (Governed::PlayerProtection(from), [Modification::AddProtection(given)]) =
            (rule.what, layer.modifications)
        {
            *given == from
        } else {
            hexproof && layer.modifications == GIVES_HEXPROOF
        };
        if !same
            || rule.players != Players::You
            || before.condition().is_some()
            || layer.condition.is_some()
            || !matches!(layer.affected, Objects::All { .. })
        {
            return None;
        }
        let permanents = self.modified_objects(layer.affected);
        let protection = if let Governed::PlayerProtection(from) = rule.what {
            self.protection(from, SaidBy::Static)
        } else {
            "hexproof".to_owned()
        };
        Some(format!("You and {permanents} have {protection}."))
    }

    /// "You, planeswalkers you control, and other creatures you control have hexproof.": a second
    /// group of permanents that a static ability of the same paragraph gives hexproof, added to
    /// the sentence that says you and the first ([`Ctx::you_and_permanents_protected`]).
    pub(super) fn and_others_have_hexproof(
        &mut self,
        ability: &Ability,
        lines: &mut [String],
    ) -> bool {
        let Some(layer) = ability.layer().filter(|layer| {
            ability.shares_paragraph()
                && layer.condition.is_none()
                && layer.modifications == GIVES_HEXPROOF
        }) else {
            return false;
        };
        let Some(line) = lines.last_mut() else {
            return false;
        };
        let Some(first) = (line.strip_prefix("You and "))
            .and_then(|rest| rest.strip_suffix(" have hexproof."))
            .map(str::to_owned)
        else {
            return false;
        };
        let second = self.modified_objects(layer.affected);
        *line = format!("You, {first}, and {second} have hexproof.");
        true
    }

    /// Whether `modifications` contains multiple color-protection grants whose union is all five
    /// colors, so they should render once as "protection from each color".
    pub(super) fn all_five_color_protections(&self, modifications: &[Modification]) -> bool {
        let mut count = 0usize;
        let mut union = Colors::NONE;
        for modification in modifications {
            if let Modification::AddProtection(Protection::ColorWords(set)) = modification {
                union = union.union(set.read(&self.words));
                count += 1;
            }
        }
        count > 1 && union == Colors::ALL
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
            Filter::Stat {
                stat: Stat::ManaValue,
                value: StatValue::Odd,
                ..
            } => "odd mana values".to_owned(),
            Filter::Stat {
                stat: Stat::ManaValue,
                value: StatValue::Even,
                ..
            } => "even mana values".to_owned(),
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
            other => self.noun(other, Kind::Permanent).plural(Kind::Permanent),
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
            SparedAuras::Yours => {
                "This effect doesn't remove Auras and Equipment you control that are already \
                 attached to it"
            }
        }),
        _ => None,
    })
}
