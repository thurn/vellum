//! The opponent's turn: answers to their attack and plays at their end step.

use super::Expert;
use crate::bounded::Quantity as _;
use vellum_card_names::names;
use vellum_engine::card::{ObjectAbility, Types};
use vellum_engine::{Layout, Opt, Zone};

impl<L: Layout> Expert<'_, L> {
    /// Their attackers are declared: remove one worth it, flash in the Emperor to exile one,
    /// or a blocker when the attack is lethal.
    pub(super) fn their_attack(&self, o: Opt<L>) -> i32 {
        let attackers: Vec<L::Slot> = self
            .creatures(self.opp())
            .filter(|&s| self.obs().object(s).is_attacking())
            .collect();
        if attackers.is_empty() {
            return 0;
        }
        let damage: i64 = attackers
            .iter()
            .map(|&s| {
                let p = self.obs().derived(s).power.quantity_i64().max(0);
                let mult = i64::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i64::MAX);
                p.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add);
        // An attack that kills us, or leaves us at 3 life or less, is worth a chump blocker.
        let chump = damage >= self.life().saturating_sub(3);
        // An attack for half our life or more, or one that kills a planeswalker of ours, is
        // worth any removal on it.
        let kills_walker = self.permanents(self.me()).any(|w| {
            self.has_type(w, Types::PLANESWALKER) && {
                let at: i64 = attackers
                    .iter()
                    .filter(|&&a| self.obs().object(a).attacked_planeswalker() == Some(w))
                    .map(|&a| {
                        let p = self.obs().derived(a).power.quantity_i64().max(0);
                        let mult =
                            i64::try_from(self.obs().shown().multiplicity(a)).unwrap_or(i64::MAX);
                        p.saturating_mul(mult)
                    })
                    .fold(0i64, i64::saturating_add);
                // One that stays with no loyalty has none to lose.
                let loyalty = self.obs().object(w).counters().loyalty.quantity_i64();
                loyalty > 0 && at >= loyalty
            }
        });
        let pressing = 2i64.saturating_mul(damage) >= self.life() || kills_walker;
        let best = attackers.iter().map(|&s| self.value(s)).max().unwrap_or(0);
        match o {
            Opt::Cast { slot, how } => match self.name(slot) {
                Some(names::THE_WANDERING_EMPEROR) if best >= 20 => 600,
                Some(
                    names::SWIFT_RECONFIGURATION
                    | names::AANGS_ICEBERG
                    | names::GET_LOST
                    | names::SINK_INTO_STUPOR,
                ) if best >= 35 || pressing => {
                    let min = if pressing { 0 } else { -1 };
                    self.removal_score(slot, self.name(slot).unwrap_or(""), how.face(), min)
                        .map_or(0, |(v, _)| 500 + v)
                }
                Some(names::SPHINX_OF_FALSE_CONCLUSIONS | names::MALCOLM_ALLURING_SCOUNDREL)
                    if chump
                        || (self.good_block(slot, &attackers)
                            && !self.obs().card(slot).is_some_and(|c| self.tithe_risk(c))) =>
                {
                    400
                }
                _ => 0,
            },
            Opt::Activate {
                slot,
                ability: ObjectAbility::Own(i),
            } if self.has_type(slot, Types::PLANESWALKER)
                && self.walker_ability(slot) == Some(i.get()) =>
            {
                800
            }
            _ => 0,
        }
    }

    /// Their end step: use the mana that would otherwise go unused, on removal, a flash
    /// threat, then cards.
    pub(super) fn their_end(&self, o: Opt<L>) -> i32 {
        self.instant_speed(o, -1)
    }

    /// What to cast or activate with mana that would otherwise go unused: removal whose
    /// target is worth its threshold, or `min` when that is not negative, a flash threat,
    /// cards.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn instant_speed(&self, o: Opt<L>, min: i32) -> i32 {
        match o {
            Opt::Cast { slot, how } => {
                let face = how.face();
                let Some(name) = self.name(slot) else {
                    return 0;
                };
                if name == names::AANGS_ICEBERG && self.deadly_crypt().is_some() {
                    return 1800;
                }
                if let Some((v, _)) = self.removal_score(slot, name, face, min) {
                    return 600 + v;
                }
                // A counterspell we have seen waits for any of them.
                let cost = self
                    .obs()
                    .card(slot)
                    .map_or(0, |c| i32::from(self.p.t.def(c).front().cost.mana_value()));
                if self.counter_known(self.mana(self.me()) - cost) {
                    return 0;
                }
                match name {
                    names::THE_WANDERING_EMPEROR => 500,
                    names::SPHINX_OF_FALSE_CONCLUSIONS => 480,
                    names::MALCOLM_ALLURING_SCOUNDREL => 450,
                    names::SNAPCASTER_MAGE => 300,
                    // "Draw three cards. Then discard two cards unless you discard an artifact
                    // card."
                    names::THIRST_FOR_DISCOVERY if self.draw_safe(3) => 200,
                    _ => 0,
                }
            }
            Opt::Activate {
                slot,
                ability: ObjectAbility::Own(i),
            } => {
                if self.obs().object(slot).zone() == Zone::Battlefield
                    && self.has_type(slot, Types::PLANESWALKER)
                {
                    return if self.walker_ability(slot) == Some(i.get()) {
                        800
                    } else {
                        0
                    };
                }
                match self.name(slot) {
                    Some(names::STAFF_OF_THE_STORYTELLER | names::JACE_VRYNS_PRODIGY)
                        if self.draw_safe(1) =>
                    {
                        100
                    }
                    Some(names::SPARAS_HEADQUARTERS) if self.lands(self.me()) >= 5 => 90,
                    // Anything else the rollout policy would do, as Currency Converter's loot,
                    // with mana that would go unused.
                    _ if min < 0 && self.p.action(o) > 0 => 50,
                    _ => 0,
                }
            }
            _ => 0,
        }
    }
}
