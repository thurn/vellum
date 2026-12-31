//! Responding to the stack: counterspell discipline.

use super::{COUNTER_SPARE, Expert, JACE_WINS, MAJOR, TITHE_MIN, wins_by_decking};
use vellum_card_names::names;
use vellum_engine::card::{CastingOption, Castings, FaceIx, Types};
use vellum_engine::layout::Queue;
use vellum_engine::state::StackEntry;
use vellum_engine::{Layout, Opt, Zone};

impl<L: Layout> Expert<'_, L> {
    /// With something on the stack, counter an opponent's spell if it is worth it, by
    /// counterspell discipline; let everything else, a teammate's spells too, resolve.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn respond(&self, top: &StackEntry<L>, o: Opt<L>) -> i32 {
        let Opt::Cast { slot, how } = o else {
            return 0;
        };
        let (face, costs) = how.parts();
        if self.p.friends.contains(top.controller()) {
            return 0;
        }
        if self.is(slot, names::SUBTLETY) {
            return self.subtlety(top, slot, costs);
        }
        if top.spell().is_none() {
            // Elite Spellbinder's trigger is about to exile a card from our hand: what we
            // could cast now is better cast than lost, as at their end step.
            let spellbinder = self.p.t.def(top.card()).name == names::ELITE_SPELLBINDER;
            return if spellbinder { self.their_end(o) } else { 0 };
        }
        let counter = self.counter_score(top, slot, face);
        // A wheel we let resolve shuffles our hand away, and their Teferi keeps us to sorcery
        // speed ("Each opponent can cast spells only any time they could cast a sorcery"):
        // what we could cast now is better cast than lost, unless we counter it.
        let teferi = self.p.t.def(top.card()).name == names::TEFERI_TIME_RAVELER;
        let countered = self.hand(self.me()).any(|s| {
            self.obs().card(s).is_some_and(|c| {
                i32::from(self.p.t.def(c).front().cost.mana_value()) <= self.mana(self.me())
            }) && self.counter_score(top, s, FaceIx::FRONT) > 0
        });
        if counter == 0 && !countered && (self.p.values.get(top.card()).wheel || teferi) {
            return self.instant_speed(o, if teferi { -1 } else { 0 });
        }
        counter
    }

    /// The score of countering the opponent's spell `top` with the card in `slot`, cast as
    /// face `face`, by counterspell discipline; 0 when it is no counter or not worth it.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn counter_score(&self, top: &StackEntry<L>, slot: L::Slot, face: FaceIx) -> i32 {
        let threat = self.threat(top);
        let held = self.obs().shown().unstacked(self.hand(self.me()));
        let spare = held.at_least(2, |slot| self.counter_cost(slot).is_some());
        let last_card = self.hand_size(self.opp()) <= 1;
        let min = if spare || last_card {
            COUNTER_SPARE
        } else {
            MAJOR
        };
        let theirs = self.mana(self.opp());
        match (self.name(slot), face) {
            // Mana Tithe: "Counter target spell unless its controller pays {1}."
            (Some(names::MANA_TITHE), _) if theirs < 1 && threat >= TITHE_MIN => 300,
            // Mana Tithe first when No More Lies alone could be paid for: paying {1} leaves too
            // little for No More Lies.
            (Some(names::MANA_TITHE), _)
                if theirs == 3
                    && threat >= min
                    && self.mana(self.me()) >= 3
                    && self.holds(names::NO_MORE_LIES) =>
            {
                300
            }
            // No More Lies: "Counter target spell unless its controller pays {3}."
            (Some(names::NO_MORE_LIES), _) if theirs < 3 && threat >= min => 290,
            (Some(names::MANA_DRAIN | names::COUNTERSPELL), _) if threat >= min => 280,
            // Reprieve: "Return target spell to its owner's hand. Draw a card." A counter for
            // tempo when its controller has not the mana to cast it again this turn, and a
            // card either way.
            (Some(names::REPRIEVE), _)
                if threat >= COUNTER_SPARE.min(min)
                    && theirs < i32::from(self.p.t.def(top.card()).front().cost.mana_value())
                    && self.draw_safe(1) =>
            {
                200
            }
            // Sink into Stupor returns the spell to its owner's hand: a counter for tempo,
            // for a major threat when no counterspell can answer it, and only when its
            // controller has not the mana to cast it again this turn.
            (Some(names::SINK_INTO_STUPOR), FaceIx::FRONT)
                if threat >= MAJOR
                    && theirs < i32::from(self.p.t.def(top.card()).front().cost.mana_value()) =>
            {
                150
            }
            _ => 0,
        }
    }

    /// The score of casting Subtlety, in full or for evoke, against the opponent's spell
    /// `top`: "choose up to one target creature spell or planeswalker spell. Its owner puts
    /// it on their choice of the top or bottom of their library." They draw it again, so it
    /// is tempo, behind the counterspells: in full for a spell worth a counter, for evoke
    /// (two cards for it) only for one that would win the game.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn subtlety(&self, top: &StackEntry<L>, slot: L::Slot, costs: Castings) -> i32 {
        let types = self.p.t.def(top.card()).face(top.face()).types;
        if top.spell().is_none() || !types.intersects(Types::CREATURE.union(Types::PLANESWALKER)) {
            return 0;
        }
        let threat = self.threat(top);
        let Some(card) = self.obs().card(slot) else {
            return 0;
        };
        let evoke = costs
            .listed(self.p.t.def(card).front())
            .any(|o| matches!(o, CastingOption::Evoke { .. }));
        match evoke {
            false if threat >= MAJOR => 160,
            true if threat >= 2 * MAJOR || (threat >= MAJOR && self.dying()) => 120,
            _ => 0,
        }
    }

    /// What letting an opponent's spell resolve would cost us: its value, or for a spell
    /// aimed at our team's, the value of what it hits; for a wheel, what it gives them over us.
    fn threat(&self, e: &StackEntry<L>) -> i32 {
        let def = self.p.t.def(e.card());
        let mut v = i32::from(self.p.values.get(e.card()).value);
        if def.name == names::JACE_WIELDER_OF_MYSTERIES && wins_by_decking(&self.p, e.controller())
        {
            v = v.max(JACE_WINS);
        }
        if self.p.values.get(e.card()).wheel {
            let theirs = self.hand_size(self.opp()) as i32;
            let ours = self.hand_size(self.me()) as i32;
            // Each player draws seven: they gain 7 - theirs, we 7 - ours.
            v = 20 * (ours - theirs);
            if def.name == names::TIME_SPIRAL {
                // It untaps six of their lands too.
                v += 30;
            }
            // Behind on board, fresh cards are their whole way back.
            if self.board(self.me()) - self.board(self.opp()) >= 100 {
                v = v.max(MAJOR + 10);
            }
        }
        // A counterspell of theirs aimed at our spell: as bad as losing the spell, unless we
        // can pay what it asks.
        let pays = match def.name {
            names::MANA_TITHE => Some(1),
            names::NO_MORE_LIES => Some(3),
            _ => None,
        };
        if pays.is_some_and(|n| self.mana(self.me()) >= n) {
            return 0;
        }
        for target in e.targets.iter() {
            let Some(r) = target.as_object() else {
                continue;
            };
            let o = self.obs().object(r.slot);
            let ours = match o.zone() {
                Zone::Battlefield | Zone::Stack => self.p.ours(r.slot),
                _ => false,
            };
            if ours {
                v = v.max(self.value(r.slot) + self.released(r.slot));
            }
        }
        if !e.costs().is_empty() && def.name == names::THIEVING_SKYDIVER {
            v += 20;
        }
        // Mana Crypt is little to a player with lands enough.
        if def.name == names::MANA_CRYPT && self.lands(self.opp()) >= 5 {
            v = v.min(10);
        }
        // Elite Spellbinder takes the best nonland card from our hand, the counterspell too.
        if def.name == names::ELITE_SPELLBINDER {
            v += self
                .hand(self.me())
                .filter(|s| !self.p.is_land(s))
                .max(|s| self.value(s))
                .unwrap_or(0)
                / 2;
        }
        v
    }
}
