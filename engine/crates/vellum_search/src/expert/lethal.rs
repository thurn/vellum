//! Removal and lethal: which creature to remove, and whether removing blockers opens a
//! lethal attack.

use super::{Expert, REMOVAL, returns_as_token, through};
use crate::bounded::Quantity as _;
use vellum_card_names::names;
use vellum_engine::card::{Ability, FaceIx, Keywords, Types};
use vellum_engine::state::Tracker;
use vellum_engine::{Layout, TurnStep};

/// The most untapped blockers [`Expert::lethal_blockers`] looks for removal among.
const WALL: usize = 12;

impl<L: Layout> Expert<'_, L> {
    /// For a removal spell: the value of its best target, if worth it, and whether that
    /// target is a planeswalker. `None` for any other card, or a removal spell with nothing
    /// worth it: a target must be worth the card's own threshold, or `min` when that is not
    /// negative.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn removal_score(
        &self,
        slot: L::Slot,
        name: &str,
        face: FaceIx,
        min: i32,
    ) -> Option<(i32, bool)> {
        // Oust's 3 life can be the 3 that keeps a low opponent alive, or that our attack this
        // turn falls short by, with the removal we have; and the card it puts into their
        // library is one to draw from a library that would otherwise run out.
        let life = self.obs().player(self.opp()).life().quantity_i64();
        if name == names::OUST
            && ((!self.dying()
                && (life <= 6 || self.attack_power(&[], None).saturating_add(3) >= life))
                || self.lethal_blockers().is_some()
                || self.obs().library(self.opp()).len() <= 1)
        {
            return None;
        }
        let threshold = match name {
            names::SINK_INTO_STUPOR if face == FaceIx::FRONT => 50,
            names::OUST | names::WINDS_OF_ABANDON => 35,
            names::GET_LOST => 50,
            names::AANGS_ICEBERG => 45,
            names::SWIFT_RECONFIGURATION => 40,
            names::PORTABLE_HOLE => 25,
            // Fractured Identity takes the permanent and gives us a copy: for a threat.
            names::FRACTURED_IDENTITY => 55,
            _ => return None,
        };
        // Dead on board, any creature is worth removing.
        let min = if min >= 0 {
            min
        } else if self.dying() {
            0
        } else {
            threshold
        };
        let card = self.obs().card(slot)?;
        let a: &Ability = self
            .p
            .t
            .def(card)
            .face(face)
            .spell_ability()
            .or_else(|| self.etb_targets(card))?;
        let spec = a.targets().first()?;
        let words = self.obs().words_of(slot);
        let target = self
            .permanents(self.opp())
            .filter(|&s| self.obs().matches(self.p.t, &spec.filter, s, &words))
            .max_by_key(|&s| self.removal_rank(name, s))?;
        let walker = self.has_type(target, Types::PLANESWALKER);
        let ours = self.obs().turn().active() == self.me();
        // A planeswalker our attack can kill this turn needs no removal.
        if walker
            && ours
            && self.attack_power(&[], None)
                >= self.obs().object(target).counters().loyalty.quantity_i64()
        {
            return None;
        }
        let v = self.removal_rank(name, target);
        (v > 0 && v >= min).then_some((v, walker))
    }

    /// What the removal spell `name` taking the opponent's permanent in `slot` is worth: its
    /// value, more for the creature that would kill us or an Aang's Iceberg holding ours, and
    /// 1000 more for a blocker whose removal opens lethal; 0 for one it would not answer.
    pub(super) fn removal_rank(&self, name: &str, slot: L::Slot) -> i32 {
        let worth = if name == names::SINK_INTO_STUPOR {
            self.bounce_value(slot)
        } else if name == names::SWIFT_RECONFIGURATION && self.is(slot, names::JACE_VRYNS_PRODIGY) {
            // A Vehicle Jace still loots, and still flips.
            0
        } else if name == names::GET_LOST && returns_as_token(&self.p, slot) {
            // It would come back as a token copy of itself.
            0
        } else if name == names::AANGS_ICEBERG && self.impending(slot) {
            // It would come back from Aang's Iceberg's exile in full, a 6/6 with Insects.
            0
        } else {
            self.value(slot) + self.killer_bonus(slot) + self.released(slot)
        };
        // Not for Oust, whose 3 life can be the 3 they survive at, nor for a blocker it would
        // not remove.
        let opens = name != names::OUST && worth > 0 && self.lethal_blocker(slot);
        worth + if opens { 1000 } else { 0 }
    }

    /// Whether removing untapped creatures of the opponent's before combat, as many as our
    /// removal and bounces could take now, would let our attack kill them when it would not
    /// now.
    pub(super) fn opens_lethal(&self) -> bool {
        self.lethal_blockers().is_some_and(|b| !b.is_empty())
    }

    /// Whether `slot` is one of the blockers whose removal before combat opens lethal.
    pub(super) fn lethal_blocker(&self, slot: L::Slot) -> bool {
        self.lethal_blockers().is_some_and(|b| b.contains(&slot))
    }

    /// The fewest untapped creatures of the opponent's whose removal before combat lets our
    /// attack kill them, no more than we have removal and bounces for this turn: empty when
    /// the attack kills already, `None` when no such set exists.
    fn lethal_blockers(&self) -> Option<&[L::Slot]> {
        self.lethal
            .get_or_init(|| {
                let life = self.obs().player(self.opp()).life().quantity_i64();
                if self.obs().turn().step() != TurnStep::PrecombatMain
                    || self.obs().turn().active() != self.me()
                {
                    return None;
                }
                // One entry for each blocker, a stack's tokens each their own, as each removal
                // takes one. No more than one past the wall below is listed.
                let blockers: Vec<L::Slot> = self
                    .creatures(self.opp())
                    .filter(|&s| !self.tapped(s))
                    .flat_map(|s| {
                        let tokens = self.obs().shown().multiplicity(s).min(WALL as u64 + 1);
                        std::iter::repeat_n(s, tokens as usize)
                    })
                    .take(WALL + 1)
                    .collect();
                // A wall of more blockers than this is not one removal or two from lethal.
                let most = if blockers.len() > WALL {
                    0
                } else {
                    self.removals_now().min(blockers.len())
                };
                // Every subset of `size` blockers, as a bit set over `blockers`.
                for size in 0..=most {
                    let found = (0u32..1 << blockers.len())
                        .filter(|m| m.count_ones() as usize == size)
                        .map(|m| {
                            (0..blockers.len())
                                .filter(|&i| m & (1 << i) != 0)
                                .map(|i| blockers[i])
                                .collect::<Vec<L::Slot>>()
                        })
                        .find(|removed| self.attack_power(removed, None) >= life);
                    if found.is_some() {
                        return found;
                    }
                }
                None
            })
            .as_deref()
    }

    /// How many of the opponent's creatures our removal and bounces could take this turn:
    /// each planeswalker of ours with a bounce it has the loyalty for and has not used (Jace,
    /// the Mind Sculptor's −1, Teferi's −3), and the removal spells in hand our mana could
    /// cast, the cheapest first. Oust is left out: its 3 life can be the 3 they survive at.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn removals_now(&self) -> usize {
        let walkers = self
            .permanents(self.me())
            .filter(|&s| !self.obs().tracked(Tracker::LoyaltyActivated, s))
            .filter(|&s| {
                let loyalty = self.obs().object(s).counters().loyalty;
                match self.name(s) {
                    Some(names::JACE_THE_MIND_SCULPTOR) => loyalty >= L::Count::from(1),
                    Some(names::TEFERI_TIME_RAVELER) => loyalty >= L::Count::from(3),
                    _ => false,
                }
            })
            .map(|s| usize::try_from(self.obs().shown().multiplicity(s)).unwrap_or(usize::MAX))
            .fold(0usize, usize::saturating_add);
        let removal = self.hand(self.me()).filter(|slot| {
            self.name(slot)
                .is_some_and(|name| name != names::OUST && REMOVAL.contains(&name))
        });
        let costs = self.obs().shown().unstacked(removal).sorted(|slot| {
            let card = self.obs().card(slot).expect("the named card in our hand");
            i32::from(self.p.t.def(card).front().cost.mana_value())
        });
        let mut mana = self.mana(self.me());
        let spells = costs
            .iter()
            .take_while(|&&c| {
                mana -= c;
                mana >= 0
            })
            .count();
        // One of them being aimed now, already paid for: a removal spell, or a walker's
        // bounce (a minus ability).
        let aiming = self.obs().stack().last().is_some_and(|e| {
            let def = self.p.t.def(e.card());
            let bounce = matches!(
                def.name,
                names::JACE_THE_MIND_SCULPTOR | names::TEFERI_TIME_RAVELER
            ) && e.ability().is_some_and(|a| {
                def.face(e.face())
                    .ability(a)
                    .cost()
                    .loyalty_change()
                    .is_some_and(|l| l < 0)
            });
            e.controller() == self.me()
                && (bounce || (def.name != names::OUST && REMOVAL.contains(&def.name)))
        });
        walkers
            .saturating_add(spells)
            .saturating_add(usize::from(aiming))
    }

    /// The damage our creatures able to attack would deal past the opponent's untapped
    /// creatures but those `removed`, one token of a stack for each time it is listed, `pumped` with one more power, as before combat; blocked
    /// as [`through`] has it.
    fn attack_power(&self, removed: &[L::Slot], pumped: Option<L::Slot>) -> i64 {
        if self.obs().turn().step() != TurnStep::PrecombatMain {
            return 0;
        }
        let flies = |s: L::Slot, k: Keywords| self.obs().derived(s).keywords.intersects(k);
        let mut attackers: Vec<(i64, bool, u64)> = Vec::new();
        for s in self.creatures(self.me()).filter(|&s| {
            let o = self.obs().object(s);
            !o.is_tapped() && !o.is_summoning_sick()
        }) {
            let power = self.obs().derived(s).power.quantity_i64().max(0);
            let flying = flies(s, Keywords::FLYING);
            let mult = self.obs().shown().multiplicity(s);
            if pumped == Some(s) {
                attackers.push((power.saturating_add(1), flying, 1));
                if mult > 1 {
                    attackers.push((power, flying, mult - 1));
                }
            } else {
                attackers.push((power, flying, mult));
            }
        }
        let blockers: Vec<(bool, u64)> = self
            .creatures(self.opp())
            .filter(|&s| !self.tapped(s))
            .map(|s| {
                let gone = removed.iter().filter(|&&r| r == s).count() as u64;
                let left = self.obs().shown().multiplicity(s).saturating_sub(gone);
                (self.reaches(s), left)
            })
            .filter(|&(_, left)| left > 0)
            .collect();
        through(attackers, blockers)
    }

    /// Whether a creature could block a flier: it has flying or reach.
    pub(super) fn reaches(&self, slot: L::Slot) -> bool {
        self.obs()
            .derived(slot)
            .keywords
            .intersects(Keywords::FLYING.union(Keywords::REACH))
    }

    /// The creature of ours whose +1/+1 counter from The Wandering Emperor's +1 ("Put a +1/+1
    /// counter on up to one target creature. It gains first strike until end of turn.") makes
    /// our attack lethal when it is not without it: one that gets past the blockers.
    pub(super) fn emperor_lethal(&self) -> Option<L::Slot> {
        let life = self.obs().player(self.opp()).life().quantity_i64();
        if self.attack_power(&[], None) >= life {
            return None;
        }
        self.creatures(self.me())
            .find(|&c| self.attack_power(&[], Some(c)) >= life)
    }

    /// The first targeted ability of a card's front face, such as Aang's Iceberg's "When
    /// this enchantment enters, exile up to one other target nonland permanent".
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn etb_targets(&self, card: L::Card) -> Option<&'static Ability> {
        self.p
            .t
            .def(card)
            .front()
            .abilities
            .iter()
            .find(|a| !a.targets().is_empty())
    }
}
