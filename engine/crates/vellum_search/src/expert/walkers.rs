//! Planeswalkers: which loyalty ability to activate, and flashback.

use super::{Expert, JACE_TELEPATH_UNBOUND, MAJOR, through};
use crate::bounded::Quantity as _;
use vellum_card_names::names;
use vellum_engine::Layout;
use vellum_engine::card::{FaceIx, Keywords, Types};

impl<L: Layout> Expert<'_, L> {
    /// The loyalty ability a planeswalker of ours should activate, by index, if any.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn walker_ability(&self, slot: L::Slot) -> Option<u8> {
        let o = self.obs().object(slot);
        let card = self.obs().card(slot)?;
        let face = self.p.t.def(card).face(o.face());
        let loyalty = o.counters().loyalty.quantity_i64();
        // An ability that would leave no loyalty is no option, short of an ultimate or a bounce
        // that opens lethal; the walker then grows instead.
        let lethal = self.opens_lethal()
            && matches!(
                self.name(slot),
                Some(names::JACE_THE_MIND_SCULPTOR | names::TEFERI_TIME_RAVELER)
            );
        let keeps = |i: u8| {
            face.abilities[usize::from(i)]
                .cost()
                .loyalty_change()
                .is_some_and(|l| loyalty.saturating_add(i64::from(l)) >= 1 || l <= -8 || lethal)
        };
        // Nor one that draws by choice when that could deck us, as Teferi, Hero of
        // Dominaria's +1.
        let draws = |i: u8| {
            o.face() == FaceIx::FRONT && self.p.values.get(card).draws(i) && !self.draw_safe(1)
        };
        self.preferred_ability(slot)
            .filter(|&i| keeps(i) && !draws(i))
            .or_else(|| {
                face.abilities
                    .iter()
                    .enumerate()
                    .position(|(i, a)| {
                        a.cost().loyalty_change().is_some_and(|l| l > 0) && !draws(i as u8)
                    })
                    .map(|i| i as u8)
            })
    }

    /// The loyalty ability the rules above prefer for a planeswalker of ours, by index.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn preferred_ability(&self, slot: L::Slot) -> Option<u8> {
        let o = self.obs().object(slot);
        let card = self.obs().card(slot)?;
        let def = self.p.t.def(card);
        let face = def.face(o.face());
        let loyalty = o.counters().loyalty.quantity_i64();
        let by_cost = |cost: i8| {
            face.abilities
                .iter()
                .position(|a| a.cost().loyalty_change() == Some(cost))
                .map(|i| i as u8)
        };
        let threatened = self.threat_past(None);
        let face_name = def.face_name(o.face());
        match face_name {
            names::JACE_THE_MIND_SCULPTOR => by_cost(self.mind_sculptor(loyalty, threatened)),
            names::TEFERI_TIME_RAVELER => {
                let target = self
                    .permanents(self.opp())
                    .filter(|&s| {
                        self.has_type(
                            s,
                            Types::ARTIFACT
                                .union(Types::CREATURE)
                                .union(Types::ENCHANTMENT),
                        ) && !self.has_type(s, Types::LAND)
                    })
                    .map(|s| self.bounce_value(s))
                    .max()
                    .unwrap_or(0);
                if target >= 45 || threatened > loyalty || self.deadly_crypt().is_some() {
                    by_cost(-3)
                } else {
                    by_cost(1)
                }
            }
            names::THE_WANDERING_EMPEROR => {
                // +1 on an attacker when one more power is lethal.
                if self.emperor_lethal().is_some() {
                    return by_cost(1);
                }
                if loyalty >= 2 && self.tapped_target(25).is_some() {
                    return by_cost(-2);
                }
                if threatened > 0 && self.creatures(self.me()).next().is_none() {
                    return by_cost(-1);
                }
                by_cost(1)
            }
            // −8: "Draw seven cards. Then if your library has no cards in it, you win the
            // game." Only when it wins.
            names::JACE_WIELDER_OF_MYSTERIES => {
                if loyalty >= 8 && self.obs().library(self.me()).len() <= 7 {
                    by_cost(-8)
                } else {
                    by_cost(1)
                }
            }
            // −8 for the emblem; −3 puts a threat third from the top of its owner's library;
            // +1 draws, unless that would deck us.
            names::TEFERI_HERO_OF_DOMINARIA => {
                if loyalty >= 8 {
                    return by_cost(-8);
                }
                let target = self
                    .permanents(self.opp())
                    .filter(|&s| !self.has_type(s, Types::LAND))
                    .map(|s| self.value(s) + self.killer_bonus(s))
                    .max()
                    .unwrap_or(0);
                let decking = !self.draw_safe(1) && target > 0;
                if loyalty >= 3 && (target >= MAJOR || threatened > loyalty || decking) {
                    by_cost(-3)
                } else {
                    by_cost(1)
                }
            }
            JACE_TELEPATH_UNBOUND => {
                // The −9 emblem mills the opponent five a spell: not toward their own Jace,
                // Wielder of Mysteries.
                if loyalty >= 9 && !self.their_jace_live() {
                    return by_cost(-9);
                }
                if loyalty >= 3 && self.flashback_worth() {
                    return by_cost(-3);
                }
                by_cost(1)
            }
            _ => face
                .abilities
                .iter()
                .position(|a| a.cost().loyalty_change().is_some_and(|l| l >= 0))
                .map(|i| i as u8),
        }
    }

    /// The loyalty cost of the ability our Jace, the Mind Sculptor should activate, with
    /// `loyalty` and facing `threatened` damage from the opponent's swing back.
    fn mind_sculptor(&self, loyalty: i64, threatened: i64) -> i8 {
        if loyalty >= 12 {
            return -12;
        }
        // Returning a blocker opens lethal.
        if self.opens_lethal() {
            return -1;
        }
        // A token worth returning is gone for good.
        let token = self
            .creatures(self.opp())
            .any(|s| self.obs().object(s).is_token() && self.bounce_value(s) >= 40);
        // +2 leaves him at loyalty + 2; the opponent's swing back decides the rest.
        if threatened >= loyalty + 2 {
            // −1 returns the creature best returned: worth it if that saves him, or on a token
            // worth it. Otherwise he is lost anyway: draw three.
            let bounced = self
                .creatures(self.opp())
                .max_by_key(|&s| self.bounce_value(s));
            if token || bounced.is_some_and(|b| self.threat_past(Some(b)) < loyalty - 1) {
                return -1;
            }
            return if self.draw_safe(3) { 0 } else { 2 };
        }
        // Dead on board ourselves, or low on life, he returns the biggest attacker.
        let low = self.life() <= 6 || self.dying();
        if low && loyalty >= 2 && self.creatures(self.opp()).next().is_some() {
            return -1;
        }
        // A big threat is worth returning even while he is safe.
        let big = self
            .creatures(self.opp())
            .any(|s| self.bounce_value(s) >= 80);
        if (big || token) && loyalty >= 2 {
            return -1;
        }
        if self.hand_size(self.me()) <= 2 && threatened < loyalty && self.draw_safe(3) {
            return 0;
        }
        2
    }

    /// The power the opponent's creatures, but `except`, could swing at us or a planeswalker
    /// of ours next turn past our creatures, each blocking one attacker it can.
    pub(super) fn threat_past(&self, except: Option<L::Slot>) -> i64 {
        self.threat_past_fewer(except, 0)
    }

    /// [`Expert::threat_past`] with `fewer` of our blockers gone first, the best of them.
    pub(super) fn threat_past_fewer(&self, except: Option<L::Slot>, fewer: usize) -> i64 {
        let attackers: Vec<(i64, bool, u64)> = self
            .creatures(self.opp())
            .map(|s| {
                let power = self.obs().derived(s).power.quantity_i64().max(0);
                (
                    power,
                    self.obs().derived(s).keywords.intersects(Keywords::FLYING),
                    // `except` is one permanent: the rest of its stack still attacks.
                    self.obs().shown().multiplicity(s) - u64::from(Some(s) == except),
                )
            })
            .filter(|&(p, _, _)| p > 0)
            .collect();
        let mut blockers: Vec<(bool, u64)> = self
            .creatures(self.me())
            .map(|s| (self.reaches(s), self.obs().shown().multiplicity(s)))
            .collect();
        // The best of them go first: those that block fliers too.
        let mut rem = fewer as u64;
        while rem > 0 && !blockers.is_empty() {
            let i = blockers.iter().position(|&(r, _)| r).unwrap_or(0);
            let drop = rem.min(blockers[i].1);
            rem -= drop;
            blockers[i].1 -= drop;
            if blockers[i].1 == 0 {
                blockers.swap_remove(i);
            }
        }
        through(attackers, blockers)
    }

    /// Whether Jace, Telepath Unbound's −3 has a spell worth casting again in our graveyard.
    fn flashback_worth(&self) -> bool {
        self.obs()
            .graveyard(self.me())
            .iter()
            .any(|&s| self.flashback(s))
    }

    /// Whether the card in our graveyard at `s` is worth casting again now.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn flashback(&self, s: L::Slot) -> bool {
        let Some(name) = self.name(s) else {
            return false;
        };
        // Jace's −3 costs no mana; casting the card still does.
        let affordable = self.obs().card(s).is_some_and(|c| {
            i32::from(self.p.t.def(c).front().cost.mana_value()) <= self.mana(self.me())
        });
        affordable
            && match name {
                names::GET_LOST | names::OUST => {
                    self.removal_score(s, name, FaceIx::FRONT, -1).is_some()
                }
                names::TIMETWISTER => self.wheel_worth(false),
                _ => false,
            }
    }
}
