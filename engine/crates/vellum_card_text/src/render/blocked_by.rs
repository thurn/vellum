//! The restrictions on which creatures may block an attacker and how many
//! ([`crate::Governed::BlockedBy`]), as Oracle prints them.

use super::Ctx;
use super::abilities::sentences;
use super::filters::Kind;
use super::words::{number, plural};
use crate::Words;
use crate::ability::Ability;
use crate::characteristics::{Supertypes, Types};
use crate::continuous::{BlockedBy, Governed};
use crate::effect::{Comparison, Objects};
use crate::filter::{Filter, Stat, StatValue};

/// The lands of "nonbasic landwalk" (see CR 702.14c).
const NONBASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
]);

/// The lands of "artifact landwalk" (see CR 702.14c).
const ARTIFACT_LAND: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]);

/// The lands of "snow landwalk" (see CR 702.14c).
const SNOW_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::SNOW),
]);

/// The lands of "legendary landwalk" (see CR 702.14c).
const LEGENDARY_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

/// The quality of the landwalk that `lands` make up, for those named other than by a land type.
fn landwalk(lands: Filter) -> Option<&'static str> {
    [
        (NONBASIC_LAND, "nonbasic"),
        (ARTIFACT_LAND, "artifact"),
        (SNOW_LAND, "snow"),
        (LEGENDARY_LAND, "legendary"),
    ]
    .into_iter()
    .find_map(|(named, quality)| (lands == named).then_some(quality))
}

/// The words of `ability`, if all it says is that its creature has a landwalk with no keyword:
/// "nonbasic landwalk", "desertwalk" (see CR 702.14a). An ability that gives one is worded as
/// giving a keyword is.
pub(super) fn landwalk_given(ability: &Ability, words: &Words) -> Option<String> {
    let Some(Governed::BlockedBy {
        attackers: Objects::This,
        by: BlockedBy::DefendingPlayerControls(lands),
        ..
    }) = ability.rule().map(|rule| rule.what)
    else {
        return None;
    };
    typed_landwalk(*lands, words)
        .or_else(|| landwalk(*lands).map(|quality| format!("{quality} landwalk")))
}

/// The land type of the landwalk that `lands` make up, for a type that no keyword names: Desert, of
/// "desertwalk" (see CR 702.14a).
fn typed_landwalk(lands: Filter, words: &Words) -> Option<String> {
    let Filter::All([Filter::Types(Types::LAND), Filter::SubtypeWord(word)]) = lands else {
        return None;
    };
    let subtype = word.read(words);
    (subtype.card_type() == Types::LAND).then(|| format!("{}walk", subtype.name().to_lowercase()))
}

impl Ctx {
    /// "Equipped creature has nonbasic landwalk." and "Desertwalk." Said of another quality, of a
    /// `group` or for a turn, the restriction is spelled out. `this` is whether the attacker is the
    /// creature with the ability, whose landwalk of a land type stands alone as printed keywords do.
    fn landwalk_restriction(
        &mut self,
        attackers: &str,
        lands: Filter,
        when: &str,
        this: bool,
        group: bool,
    ) -> String {
        if !group && when.is_empty() {
            if let Some(walk) = typed_landwalk(lands, &self.words) {
                return if this {
                    walk
                } else {
                    format!("{attackers} has {walk}")
                };
            }
            if let Some(quality) = landwalk(lands) {
                return if this {
                    format!("{quality} landwalk")
                } else {
                    format!("{attackers} has {quality} landwalk")
                };
            }
        }
        let controlled = self
            .noun(lands, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!(
            "{attackers} can't be blocked{when} as long as defending player controls {controlled}"
        )
    }

    /// "[Attackers] can't be blocked by Walls.", "... except by creatures with flying.", "...
    /// by more than one creature.", "... except by three or more creatures." and "... by
    /// creatures with greater power." `when` follows "blocked": "" of a static ability, " this
    /// turn" of a resolved effect's ("Target creature can't be blocked this turn except by
    /// creatures with flying.").
    pub(super) fn blocking_restriction(
        &mut self,
        attackers: Objects,
        by: BlockedBy,
        when: &str,
    ) -> String {
        if let Some(blocker) = by.targeted_blocker() {
            let blocker = self.objects(blocker);
            let attacker = self.objects(attackers);
            return format!("{blocker} can't block {attacker}{when}");
        }
        // "Each creature you control can't be blocked by more than one creature.": how many may
        // block is counted for each attacker. A quality of the blockers is said of them together,
        // "Creatures you control can't be blocked ...", with no "all".
        let counted = matches!(by, BlockedBy::AtLeast(_) | BlockedBy::AtMost(_));
        // "Each creature you control can't be blocked as long as defending player controls an
        // artifact land.": each may attack another player. A group has no landwalk.
        let group = matches!(attackers, Objects::All { .. });
        let counted = counted || matches!(by, BlockedBy::DefendingPlayerControls(_));
        let this = attackers == Objects::This;
        let attackers = if let Objects::All { zone, filter } = attackers {
            if counted {
                format!("each {}", self.every_object(zone, filter, false))
            } else {
                self.every_object(zone, filter, true)
            }
        } else {
            self.objects(attackers)
        };
        if matches!(by, BlockedBy::ExactlyOneIfAble) {
            return format!("{attackers} must be blocked{when} by exactly one creature if able");
        }
        if let BlockedBy::AtLeastIfAble(n) = by {
            return format!(
                "{attackers} must be blocked{when} by {} or more creatures if able",
                number(n)
            );
        }
        // "Creatures with power less than this creature's power can't block it.": said of the
        // blockers, for want of a word for lesser power that names no number.
        if matches!(by, BlockedBy::LesserPower) {
            return format!(
                "creatures with power less than {attackers}'s power can't block it{when}"
            );
        }
        // "Creatures with power less than this creature's power can't block creatures you control."
        if matches!(by, BlockedBy::SourceLesserPower) {
            let this = self.this_word();
            return format!(
                "creatures with power less than {this}'s power can't block {attackers}{when}"
            );
        }
        if let BlockedBy::DefendingPlayerControls(filter) = by {
            return self.landwalk_restriction(&attackers, *filter, when, this, group);
        }
        // "Creatures with power less than the number of Islands you control can't block this
        // creature.": a power below a counted number is said of the blockers. So is a missing
        // keyword for a turn: "Creatures without defender can't block this creature this turn."
        if let BlockedBy::Matching(
            &filter @ (Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::LessThan,
                value: StatValue::Amount(_),
            }
            | Filter::Not(Filter::Keywords(_))),
        ) = by
            && (matches!(filter, Filter::Stat { .. }) || !when.is_empty())
        {
            let blockers = self.creatures_matching(filter);
            return format!("{blockers} can't block {attackers}{when}");
        }
        let blockers = match by {
            // "Walls": a creature type alone is its plural.
            BlockedBy::Matching(Filter::SubtypeWord(word)) => {
                format!("by {}", plural(word.read(&self.words).name()))
            }
            BlockedBy::Matching(_)
                if by.names_a_chosen_color() && self.chose == Some(crate::ChosenKind::Color) =>
            {
                "by creatures of that color".to_owned()
            }
            // Creature types alone name the creatures: "by Eldrazi Scions".
            BlockedBy::Matching(&filter @ Filter::All(parts))
                if parts
                    .iter()
                    .all(|part| matches!(part, Filter::SubtypeWord(_))) =>
            {
                let noun = self.noun(filter, Kind::Permanent);
                format!("by {}", noun.plural(Kind::Permanent))
            }
            BlockedBy::Matching(filter) => format!("by {}", self.creatures_matching(*filter)),
            // "Except by Rogues".
            BlockedBy::OnlyMatching(Filter::SubtypeWord(word)) => {
                format!("except by {}", plural(word.read(&self.words).name()))
            }
            BlockedBy::OnlyMatching(_) | BlockedBy::OnlyMatchingOrInPile(_) => {
                self.blocked_except(by)
            }
            BlockedBy::AtLeast(n) => format!("except by {} or more creatures", number(n)),
            BlockedBy::AtMost(1) => "by more than one creature".to_owned(),
            BlockedBy::AtMost(n) => format!("by more than {} creatures", number(n)),
            BlockedBy::GreaterPower => "by creatures with greater power".to_owned(),
            BlockedBy::LesserPower => "by creatures with less power".to_owned(),
            BlockedBy::AllDefendingCreatures => {
                "unless all creatures defending player controls block it".to_owned()
            }
            BlockedBy::UnlessAttackingOwner => {
                "unless it's attacking its owner or a permanent its owner controls".to_owned()
            }
            BlockedBy::SourceLesserPower
            | BlockedBy::DefendingPlayerControls(_)
            | BlockedBy::ExactlyOneIfAble
            | BlockedBy::AtLeastIfAble(_) => {
                unreachable!("said above")
            }
        };
        // "... can't be blocked by creatures with power 2 or less this turn.", but "...
        // can't be blocked this turn except by creatures with flying."
        if matches!(by, BlockedBy::Matching(_)) {
            return format!("{attackers} can't be blocked {blockers}{when}");
        }
        format!("{attackers} can't be blocked{when} {blockers}")
    }

    /// "Except by creatures with flying", and "except by creatures with flying and creatures in a
    /// pile with the chosen label". Empty of a restriction that has no exception for a quality.
    pub(super) fn blocked_except(&mut self, by: BlockedBy) -> String {
        match by {
            BlockedBy::OnlyMatching(filter) => {
                format!("except by {}", self.creatures_matching(*filter))
            }
            BlockedBy::OnlyMatchingOrInPile(filter) => format!(
                "except by {} and creatures in a pile with the chosen label",
                self.creatures_matching(*filter)
            ),
            _ => String::new(),
        }
    }

    /// One sentence for two rules about who blocks one creature: [`Self::combat_only_with`] or
    /// [`Self::must_be_blocked_twice`].
    pub(super) fn two_blocking_rules(
        &mut self,
        first: &Ability,
        second: &Ability,
    ) -> Option<String> {
        (self.combat_only_with(first, second)).or_else(|| self.must_be_blocked_twice(first, second))
    }

    /// "Gorm must be blocked if able, and Gorm must be blocked by two or more creatures if able.": two
    /// requirements of one attacker, each a clause of its own. `None` of any other pair of rules.
    fn must_be_blocked_twice(&mut self, first: &Ability, second: &Ability) -> Option<String> {
        if first.condition().is_some() || second.condition().is_some() {
            return None;
        }
        let (
            Governed::MustBeBlocked(attacker),
            Governed::BlockedBy {
                attackers,
                by: by @ BlockedBy::AtLeastIfAble(_),
            },
        ) = (first.rule()?.what, second.rule()?.what)
        else {
            return None;
        };
        (attacker == attackers).then(|| {
            let several = self.blocking_restriction(attackers, by, "");
            let attacker = self.objects(attacker);
            sentences(&[format!("{attacker} must be blocked if able, and {several}")])
        })
    }

    /// "This token can't block or be blocked by non-Spirit creatures.": the two rules that
    /// let a creature fight only creatures of one type, listed in either order. `None` of any
    /// other pair of rules.
    pub(super) fn combat_only_with(&mut self, first: &Ability, second: &Ability) -> Option<String> {
        if first.condition().is_some() || second.condition().is_some() {
            return None;
        }
        let ((
            Governed::BlockedBy {
                attackers: Objects::This,
                by: BlockedBy::OnlyMatching(blockers @ Filter::SubtypeWord(_)),
            },
            Governed::BlocksOnly {
                blockers: Objects::This,
                attackers,
            },
        )
        | (
            Governed::BlocksOnly {
                blockers: Objects::This,
                attackers,
            },
            Governed::BlockedBy {
                attackers: Objects::This,
                by: BlockedBy::OnlyMatching(blockers @ Filter::SubtypeWord(_)),
            },
        )) = (first.rule()?.what, second.rule()?.what)
        else {
            return None;
        };
        (attackers == blockers).then(|| {
            let others = self.creatures_matching(Filter::Not(blockers));
            let this = self.this_word();
            sentences(&[format!("{this} can't block or be blocked by {others}")])
        })
    }
}
