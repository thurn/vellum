//! Who has goaded a creature, whatever made it goaded: a spell or ability that goaded it, an
//! effect that keeps it goaded for a while, or a static ability.
//!
//! Implements: none. Reads who goads a creature, for the rules that ask.

use vellum_card::{Filter, Governed, Group, Objects, Words};

use super::super::{Affects, Kinds, Payload};
use crate::PlayerSet;
use crate::filter::{Evaluate as _, names_as_x};
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::rule_changes::{RuleKind, Rules};
use crate::state::State;
use crate::store::SeatBoundKind;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The players other than whom the creature in `slot` must attack because it is goaded now
    /// (see [CR 701.15b]): "A goaded creature attacks each combat if able and attacks a player other
    /// than the controller of the permanent, spell, or ability that caused it to be goaded if
    /// able." It is goaded when there is one. Each player counts once, however many of their
    /// permanents, spells and abilities goad it (see [CR 701.15d]): "Once a player has goaded a
    /// creature, the same player goading it again has no effect."
    ///
    /// Empty, after one test, in a game with no card that goads.
    ///
    /// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
    /// [CR 701.15d]: https://yawgatog.com/resources/magic-rules/#R70115d
    #[inline]
    pub fn goaders_of(&self, t: &GameTable, slot: L::Slot) -> PlayerSet {
        let goads = t.rules_of(RuleKind::Goaded);
        if goads.is_empty() {
            PlayerSet::default()
        } else {
            self.goaders_by(t, slot, goads)
        }
    }

    #[cold]
    #[inline(never)]
    fn goaders_by(&self, t: &GameTable, slot: L::Slot, goads: Rules) -> PlayerSet {
        let mut goaders = PlayerSet::default();
        if !self.object(slot).on_battlefield() {
            return goaders;
        }
        let affected = Affects::object(self.object_ref(slot));
        for e in self.effects.of(Kinds::RULE) {
            if e.affected != affected {
                continue;
            }
            if let Payload::RuleBy(rule, you) = e.payload {
                // An effect that says how long the creature is goaded keeps its controller.
                if goads.contains(rule) {
                    goaders.insert(seat(you));
                }
            } else if let Payload::Rule(rule) = e.payload
                && goads.contains(rule)
                && let Some((SeatBoundKind::NextTurn, player)) = e.duration.seated()
            {
                goaders.insert(player);
            }
        }
        // A goad that only an effect starts is about no objects, so the rest is skipped in a game
        // whose cards goad in no other way.
        if goads
            .iter()
            .any(|id| !matches!(t.rule(id).what, Governed::Goaded))
        {
            self.static_goaders(t, slot, goads, &mut goaders);
        }
        goaders
    }

    /// Adds the controller of each permanent whose static ability goads the creature in `slot`,
    /// and each player for whom an effect goads a group of creatures it is one of.
    fn static_goaders(&self, t: &GameTable, slot: L::Slot, goads: Rules, to: &mut PlayerSet) {
        for (maker, derived) in self.permanents_with_derived() {
            let you = derived.controller;
            if to.contains(you) {
                continue;
            }
            // The table takes no condition on a static ability that goads.
            let goaded = self.abilities(t, maker).any(|(_, ability)| {
                ability.kind() == vellum_card::AbilityKind::Static
                    && ability.rule().is_some_and(|rule| {
                        let Governed::GoadedMatching(objects) = rule.what else {
                            return false;
                        };
                        if let Some(Group { filter, other }) = rule.what.group() {
                            return !(other && maker == slot && self.multiplicity(slot) == 1)
                                && filter.matches_x(
                                    self,
                                    t,
                                    slot,
                                    you,
                                    &self.words_of(maker),
                                    self.goaded_as_x(t, maker, &filter),
                                );
                        }
                        // The table takes no other objects of a static ability.
                        if objects == Objects::This {
                            maker == slot
                        } else {
                            self.object(maker).attached_to() == Some(slot)
                        }
                    })
            });
            if goaded {
                to.insert(you);
            }
        }
        let accepts =
            |filter: Filter, you, by| filter.matches_x(self, t, slot, you, &Words::NONE, by);
        for you in self.seated().in_seat_order() {
            let mut started = self.started_group_rules(you, goads);
            if started.any(|(id, by, _)| {
                (t.rule(id).what.started_group()).is_some_and(|filter| accepts(filter, you, by))
            }) {
                to.insert(you);
            }
        }
    }

    /// What `filter`, of the creatures that the static ability of `maker` goads, reads as its
    /// number: the maker's power for "with power less than [this]'s power", and else what
    /// [`names_as_x`] says.
    fn goaded_as_x(&self, t: &GameTable, maker: L::Slot, filter: &Filter) -> u32 {
        if filter.reads_source_power() {
            let power = self.power(t, maker).to_i64();
            u32::try_from(power.max(0)).unwrap_or(u32::MAX)
        } else {
            names_as_x(self, t, maker, filter)
        }
    }
}

/// The player whose index an effect kept as its amount.
fn seat(index: u32) -> Seat {
    Seat::new(u8::try_from(index).expect("a seat fits in u8"))
}
