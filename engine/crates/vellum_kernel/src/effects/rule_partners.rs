//! The rule changes resolved effects make for one object that are about something besides
//! it: the attackers a creature must block if able, and the players who goaded it. And the rule
//! changes they make for a player, each as often as an effect started it.
//!
//! Implements: none. Reads the Effects store's rule changes, cited where the rules read them.

use vellum_card::Words;

use super::{Affects, ContinuousEffect, Kinds, Payload, Subject};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::player_set::PlayerSet;
use crate::rule_changes::{RuleId, Rules};
use crate::state::State;
use crate::store::SeatBoundKind;
use crate::table::GameTable;

mod goaded;

impl<L: Layout> State<L> {
    /// The objects the rule change the game numbered `rule` is about for `object`, of the
    /// effects that started it for that pair ([`Continuous::RuleWith`]), each once for each
    /// such effect: the attackers a creature must block if able. An object that has left
    /// since is still named, as it was, and is current no more ([`State::is_current`]). An effect
    /// that waits for a turn to begin names none yet.
    #[cold]
    #[inline(never)]
    pub fn rule_partners(
        &self,
        object: ObjectRef<L>,
        rule: RuleId,
    ) -> impl Iterator<Item = ObjectRef<L>> + '_ {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let Payload::RuleWith(id, other) = e.payload else {
                return None;
            };
            (id == rule && e.affected == affected && !e.duration.is_waiting()).then_some(other)
        })
    }

    /// The rule changes resolved effects make for `player`, without those of the permanents'
    /// static abilities ([`State::rules_for`] has both).
    #[inline]
    pub fn started_rules_for(&self, player: Seat) -> Rules {
        self.effects.rules[player.index()]
    }

    /// Those of `among` that resolved effects make for `player`, each once for each effect that
    /// started it, with the amount the effect read as it began ([`Continuous::RuleBy`]), 0 for one
    /// that reads none: two effects that each take {1} off a cost take {2} off it.
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn started_rules_each(
        &self,
        player: Seat,
        among: Rules,
    ) -> impl Iterator<Item = (RuleId, u32)> + '_ {
        let rules = self.effects.of(Kinds::RULE).iter();
        rules.filter_map(move |e| {
            let (whose, rule) = e.player_rule()?;
            let by = if let Payload::RuleBy(_, by) = e.payload {
                by
            } else {
                0
            };
            (whose == player && among.contains(rule)).then_some((rule, by))
        })
    }

    /// [`State::started_rules_each`], each with the words that the effect's text had as it began (see
    /// CR 611.2c), whatever text changes have begun or ended since.
    #[cold]
    #[inline(never)]
    pub fn started_rules_worded(
        &self,
        player: Seat,
        among: Rules,
    ) -> impl Iterator<Item = (RuleId, u32, Words)> + '_ {
        let words = move |timestamp, rule| {
            (self.effects.of(Kinds::TEXT).iter())
                .find_map(|e| {
                    let Payload::RuleWords(of, words) = e.payload else {
                        return None;
                    };
                    (of == rule
                        && e.timestamp == timestamp
                        && e.affected == Affects::Player(player))
                    .then_some(words)
                })
                .unwrap_or(Words::NONE)
        };
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let (whose, rule) = e.player_rule()?;
            let by = if let Payload::RuleBy(_, by) = e.payload {
                by
            } else {
                0
            };
            (whose == player && among.contains(rule)).then(|| (rule, by, words(e.timestamp, rule)))
        })
    }

    /// Notes that the effect started last, which changes `rule` for `player`, reads its text through
    /// `words`, the text changes on the spell or ability that started it. A second entry beside the
    /// effect keeps them, since an entry has no room for both.
    ///
    /// # Errors
    ///
    /// When the store is full.
    #[cold]
    #[inline(never)]
    pub fn word_latest_rule(
        &mut self,
        player: Seat,
        rule: RuleId,
        words: Words,
    ) -> Result<(), Full> {
        let begun = self.effects.entries.iter().last().copied();
        let Some(begun) = begun.filter(|e| e.stated_player_rule() == Some((player, rule))) else {
            return Ok(());
        };
        self.effects.entries.push(ContinuousEffect {
            payload: Payload::RuleWords(rule, words),
            ..begun
        })?;
        self.effects.kinds.0 |= Kinds::TEXT;
        Ok(())
    }

    /// The least number that no effect in force or still waiting keeps for `rule`
    /// ([`Continuous::RuleBy`]). An effect about a player that leaves some objects out keeps one such
    /// number itself and with each of them, so two effects of one rule never share what they leave
    /// out.
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn unused_rule_number(&self, rule: RuleId) -> u32 {
        let mut number = 0;
        while (self.effects.of(Kinds::RULE).iter())
            .any(|e| matches!(e.payload, Payload::RuleBy(id, by) if id == rule && by == number))
        {
            number += 1;
        }
        number
    }

    /// [`State::started_rules_each`], each with the object the effect leaves out of what the rule
    /// is about, if it does ([`Continuous::PlayerRuleWith`]), as it was when the effect began. A
    /// permanent that has left and returned is a new object, which is not left out (see [CR 400.7]):
    /// "An object that moves from one zone to another becomes a new object with no memory of, or
    /// relation to, its previous existence."
    ///
    /// [`Continuous::PlayerRuleWith`]: super::Continuous::PlayerRuleWith
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    #[cold]
    #[inline(never)]
    pub fn started_group_rules(
        &self,
        player: Seat,
        among: Rules,
    ) -> impl Iterator<Item = (RuleId, u32, Option<ObjectRef<L>>)> + '_ {
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let (whose, rule) = e.player_rule()?;
            let (by, spared) = if let Payload::RuleBy(_, by) = e.payload {
                (by, None)
            } else if let Payload::RuleWith(_, spared) = e.payload {
                (0, Some(spared))
            } else {
                (0, None)
            };
            (whose == player && among.contains(rule)).then_some((rule, by, spared))
        })
    }

    /// The card that started each resolved effect that makes one of `among` for `player` now and
    /// keeps a number ([`Continuous::RuleBy`]), with that number: the colors, as a set of
    /// [`vellum_card::Colors`], of each "you gain protection from the color of your choice".
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn started_rule_sources(
        &self,
        player: Seat,
        among: Rules,
    ) -> impl Iterator<Item = (L::Card, u32)> + '_ {
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let Payload::RuleBy(_, by) = e.payload else {
                return None;
            };
            let (whose, rule) = e.player_rule()?;
            (whose == player && among.contains(rule)).then_some((e.source, by))
        })
    }

    /// The player still in the game for whom the last effect to begin of those that make one of
    /// `among` for a player does so, or `None` while no effect does.
    #[cold]
    #[inline(never)]
    pub fn latest_player_of_rule(&self, among: Rules) -> Option<Seat> {
        (self.effects.of(Kinds::RULE).iter())
            .filter_map(|e| Some((e.timestamp, e.player_rule()?)))
            .filter(|&(_, (player, rule))| among.contains(rule) && self.players().contains(player))
            .max_by_key(|&(began, _)| began)
            .map(|(_, (player, _))| player)
    }

    /// The number that the last effect to begin of those that make one of `among` for `player`
    /// began with ([`Continuous::RuleBy`]), after its timestamp, or `None` while no effect makes
    /// one: of two effects that each say who chooses how a player's creatures block, the later one
    /// is obeyed.
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn latest_rule_number(&self, player: Seat, among: Rules) -> Option<(u16, u32)> {
        (self.effects.of(Kinds::RULE).iter())
            .filter_map(|e| {
                let Payload::RuleBy(rule, by) = e.payload else {
                    return None;
                };
                let (whose, _) = e.player_rule()?;
                (whose == player && among.contains(rule)).then_some((e.timestamp, by))
            })
            .max_by_key(|&(began, _)| began)
    }

    /// The numbers that resolved effects on `object` began with, of the rule changes `among`
    /// that keep one ([`Continuous::RuleBy`]): the color, as a set of [`vellum_card::Colors`],
    /// of each "it can't be blocked by creatures of that color this turn", the seat of each
    /// "it can't be blocked by creatures that player controls this turn", or the seat of each
    /// "it attacks that player this turn if able". One that waits for a combat phase to begin names
    /// none yet.
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn object_rule_numbers(
        &self,
        object: ObjectRef<L>,
        among: Rules,
    ) -> impl Iterator<Item = u32> + '_ {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let Payload::RuleBy(rule, by) = e.payload else {
                return None;
            };
            (e.affected == affected && among.contains(rule) && !e.duration.is_waiting())
                .then_some(by)
        })
    }

    /// Those of `among` that resolved effects make for the object `object`, each once for each
    /// effect that started it ([`State::effect_rules_on`] has each once): two effects that each
    /// let a creature block an additional creature let it block two more.
    #[cold]
    #[inline(never)]
    pub fn object_rules_each(
        &self,
        object: ObjectRef<L>,
        among: Rules,
    ) -> impl Iterator<Item = RuleId> + '_ {
        let affected = Affects::object(object);
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let Payload::Rule(rule) = e.payload else {
                return None;
            };
            (e.affected == affected && among.contains(rule)).then_some(rule)
        })
    }

    /// Ends the effects that hold the rule change the game numbered `rule` for `player`, and
    /// gives the card of the first, if there was one: "the next spell you cast this turn can't be
    /// countered" is such an effect, which the next spell takes from its caster.
    #[cold]
    #[inline(never)]
    pub fn take_rule_from(&mut self, player: Seat, rule: RuleId) -> Option<L::Card> {
        let held = |e: &ContinuousEffect<L>| {
            e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::Rule(id) | Payload::RuleBy(id, _) if id == rule)
        };
        let words = |e: &ContinuousEffect<L>| {
            e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::RuleWords(id, _) if id == rule)
        };
        let source = self.effects.entries.iter().find(|e| held(e))?.source;
        let done = self.effects.end(|e| !held(e) && !words(e));
        self.settle_ended(done);
        Some(source)
    }

    /// Ends the first effect to start that holds the rule change the game numbered `rule` for
    /// `player` with a number other than 0 ([`Continuous::RuleBy`]), and gives its card and the
    /// number. An effect that holds the same rule change with no number stays.
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn take_numbered_rule_from(
        &mut self,
        player: Seat,
        rule: RuleId,
    ) -> Option<(L::Card, u32)> {
        let (source, number, began) = self.effects.entries.iter().find_map(|e| {
            let Payload::RuleBy(id, number) = e.payload else {
                return None;
            };
            (e.affected == Affects::Player(player) && id == rule && number != 0).then_some((
                e.source,
                number,
                e.timestamp,
            ))
        })?;
        let done = self.effects.end(|e| {
            !(e.affected == Affects::Player(player)
                && e.timestamp == began
                && (e.payload == Payload::RuleBy(rule, number)
                    || matches!(e.payload, Payload::RuleWords(id, _) if id == rule)))
        });
        self.settle_ended(done);
        Some((source, number))
    }

    /// The nonzero numbers that resolved effects on `player` began with, for the rule change the
    /// game numbered `rule` ([`Continuous::RuleBy`]).
    ///
    /// [`Continuous::RuleBy`]: super::Continuous::RuleBy
    #[cold]
    #[inline(never)]
    pub fn player_rule_numbers(
        &self,
        player: Seat,
        rule: RuleId,
    ) -> impl Iterator<Item = u32> + '_ {
        (self.effects.of(Kinds::RULE).iter()).filter_map(move |e| {
            let Payload::RuleBy(id, by) = e.payload else {
                return None;
            };
            (e.affected == Affects::Player(player) && id == rule && by != 0).then_some(by)
        })
    }

    /// Like [`Self::take_numbered_rule_from`], ending only the first effect whose nonzero number
    /// passes `matches`.
    #[cold]
    #[inline(never)]
    pub fn take_matching_numbered_rule_from(
        &mut self,
        player: Seat,
        rule: RuleId,
        matches: &dyn Fn(u32) -> bool,
    ) -> Option<(L::Card, u32)> {
        let (source, number, began) = self.effects.entries.iter().find_map(|e| {
            let Payload::RuleBy(id, number) = e.payload else {
                return None;
            };
            (e.affected == Affects::Player(player) && id == rule && number != 0 && matches(number))
                .then_some((e.source, number, e.timestamp))
        })?;
        let done = self.effects.end(|e| {
            !(e.affected == Affects::Player(player)
                && e.timestamp == began
                && (e.payload == Payload::RuleBy(rule, number)
                    || matches!(e.payload, Payload::RuleWords(id, _) if id == rule)))
        });
        self.settle_ended(done);
        Some((source, number))
    }

    /// Ends the last effect to start that holds the rule change the game numbered `rule` for
    /// `player`, if one lasts still: what an offer to cast a spell for less started, and the
    /// spell did not end.
    #[cold]
    #[inline(never)]
    pub fn end_latest_rule(&mut self, player: Seat, rule: RuleId) {
        let held = |e: &ContinuousEffect<L>| {
            e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::Rule(id) if id == rule)
        };
        let entries = self.effects.entries.as_slice();
        let Some(latest) = entries.iter().rfind(|e| held(e)).map(|e| e.timestamp) else {
            return;
        };
        let done = (self.effects).end(|e| {
            let words = matches!(e.payload, Payload::RuleWords(id, _) if id == rule)
                && e.affected == Affects::Player(player);
            !((held(e) || words) && e.timestamp == latest)
        });
        self.settle_ended(done);
    }

    /// Ends one effect that holds `rule` with `source` for `player`, if one lasts still: a
    /// one-play permission to play a card exiled with `source`, used as soon as a card is played
    /// under it.
    #[cold]
    #[inline(never)]
    pub fn end_one_rule_with(&mut self, player: Seat, rule: RuleId, source: ObjectRef<L>) -> bool {
        let held = |e: &ContinuousEffect<L>| {
            e.affected == Affects::Player(player) && e.payload == Payload::RuleWith(rule, source)
        };
        let entries = self.effects.entries.as_slice();
        let Some(earliest) = entries.iter().find(|e| held(e)).map(|e| e.timestamp) else {
            return false;
        };
        let done = (self.effects).end(|e| !(held(e) && e.timestamp == earliest));
        self.settle_ended(done);
        true
    }

    /// The players whose spells and abilities goaded the creature `object` until their next turn
    /// ([`vellum_card::Effect::Goad`]), leaving out whatever else goads it ([`State::goaders_of`])
    /// (see [CR 701.15a]): "Until the next turn of the controller of that spell or ability,
    /// that creature is goaded." Each is the player of an effect on it that started `goaded`,
    /// the game's number for [`vellum_card::GOADED`], and lasts until that player's next turn.
    /// Each player counts once (see [CR 701.15d]): "Once a player has goaded a creature, the
    /// same player goading it again has no effect."
    ///
    /// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
    /// [CR 701.15d]: https://yawgatog.com/resources/magic-rules/#R70115d
    #[cold]
    #[inline(never)]
    pub fn goaders(&self, object: ObjectRef<L>, goaded: RuleId) -> PlayerSet {
        let affected = Affects::object(object);
        let mut goaders = PlayerSet::default();
        for e in self.effects.of(Kinds::RULE) {
            if e.affected == affected
                && e.payload == Payload::Rule(goaded)
                && let Some((SeatBoundKind::NextTurn, player)) = e.duration.seated()
            {
                goaders.insert(player);
            }
        }
        goaders
    }

    /// Whether the rule change the game numbered `rule` applies to `to` now, a player or a
    /// permanent, whoever makes it: for tools and tests. The rules ask for the sets, by
    /// kind ([`State::rules_for`], [`State::effect_rules_on`]).
    ///
    /// # Panics
    ///
    /// In debug builds, for a player while the layer results are stale.
    #[inline]
    pub fn rule_applies(&self, t: &GameTable, rule: RuleId, to: Subject<L>) -> bool {
        match to {
            Subject::Player(player) => self.rules_for(player).contains(rule),
            Subject::Object(object) => {
                let own = self.definition(object.slot).rules(t);
                own.without(t.player_rules())
                    .union(self.effect_rules_on(object))
                    .contains(rule)
            }
        }
    }
}
