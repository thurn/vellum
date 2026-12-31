//! Paying, targeting and choosing, and questions while resolving.

use super::{DRAW_MIN, Expert, JACE_TELEPATH_UNBOUND, REMOVAL};
use crate::bounded::Quantity as _;
use crate::rollout::{Candidate, best};
use vellum_card_names::names;
use vellum_engine::card::{ManaColor, Purpose, Types};
use vellum_engine::{Choice, Decision, Layout, Opt, TurnStep, Zone};

impl<L: Layout> Expert<'_, L> {
    /// What the mana we have left could still cast: the values of the cards in hand our
    /// untapped sources could pay for, color by color, and a little for each mana.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn castable(&self) -> i32 {
        let me = self.me();
        let pool = self.obs().player(me).mana();
        let mana_i32 = |m: L::Mana| m.quantity();
        // White only, blue only, either, and colorless sources.
        let (mut w, mut u, mut both, mut c) = (
            mana_i32(pool[ManaColor::White]),
            mana_i32(pool[ManaColor::Blue]),
            0,
            0,
        );
        c += mana_i32(pool[ManaColor::Colorless]);
        for s in self.permanents(me).filter(|&s| !self.tapped(s)) {
            let (kind, each) = match (self.makes(s), self.name(s)) {
                ((true, true), _) => (&mut both, 1),
                ((true, false), _) => (&mut w, 1),
                ((false, true), _) => (&mut u, 1),
                (_, Some(names::STRIP_MINE)) => (&mut c, 1),
                (_, Some(names::MANA_CRYPT)) => (&mut c, 2),
                _ => continue,
            };
            let tokens = i32::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i32::MAX);
            *kind = kind.saturating_add(tokens.saturating_mul(each));
        }
        let total = w + u + both + c;
        3 * total
            + self.obs().shown().unstacked(self.hand(me)).sum(|slot| {
                let Some(card) = self.obs().card(slot) else {
                    return 0;
                };
                let f = self.p.t.def(card).front();
                if f.types.intersects(Types::LAND) {
                    return 0;
                }
                let (need_w, need_u) = (i32::from(f.cost.symbols[0]), i32::from(f.cost.symbols[1]));
                let short = (need_w - w).max(0) + (need_u - u).max(0);
                if short <= both && i32::from(f.cost.mana_value()) <= total {
                    self.value(slot)
                } else {
                    0
                }
            })
    }

    /// What returning a permanent of the opponent's to its owner's hand is worth: what it
    /// takes from them, and more for a blocker whose return opens lethal, the creature that
    /// would kill us, or an Aang's Iceberg holding a permanent of ours.
    pub(super) fn bounce_value(&self, slot: L::Slot) -> i32 {
        // Before combat, returning a blocker may open lethal; dead on board, the creature
        // that would kill us is the one to return.
        let lethal = if self.lethal_blocker(slot) { 500 } else { 0 };
        self.returned(slot) + lethal + self.killer_bonus(slot) + self.released(slot)
    }

    /// What returning the permanent in `slot` to its owner's hand takes from them, by itself:
    /// a token ceases to exist, but Mana Crypt comes back for free and a creature with an
    /// enters-the-battlefield ability comes back with it again.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn returned(&self, slot: L::Slot) -> i32 {
        let v = self.value(slot);
        if self.obs().object(slot).is_token() {
            return v + 15;
        }
        // A planeswalker comes back with its printed loyalty: returning it takes the loyalty
        // it gained and the mana to cast it again. One whose printed loyalty is X gained none: its
        // owner pays for the same loyalty again.
        if self.has_type(slot, Types::PLANESWALKER)
            && let Some(card) = self.obs().card(slot)
        {
            let f = self.p.t.def(card).face(self.obs().object(slot).face());
            let loyalty = self.obs().object(slot).counters().loyalty.quantity();
            let x = if f.loyalty_x { loyalty.max(0) } else { 0 };
            let gained = loyalty - x - i32::from(f.starting_loyalty(0));
            return 6 * gained.max(0) + 4 * (i32::from(f.cost.mana_value()) + x);
        }
        match self.name(slot) {
            // Their Swift Reconfiguration on our team's creature: returning it frees the creature,
            // but it has flash and costs {W}, so with a white mana up they put it straight
            // back.
            Some(names::SWIFT_RECONFIGURATION) if self.colors_up(self.opp()).0 >= 1 => 0,
            Some(names::SWIFT_RECONFIGURATION) => {
                let host = self
                    .obs()
                    .object(slot)
                    .attached_to()
                    .filter(|&h| self.p.ours(h))
                    .and_then(|h| self.obs().card(h));
                v + host.map_or(0, |c| i32::from(self.p.values.get(c).value))
            }
            Some(names::MANA_CRYPT) => 0,
            Some(
                names::ELITE_SPELLBINDER
                | names::THUNDERTRAP_TRAINER
                | names::THIEVING_SKYDIVER
                | names::STAFF_OF_THE_STORYTELLER,
            ) => v / 4,
            // Recast for impending it is little set back; a full one costs seven again.
            Some(names::OVERLORD_OF_THE_MISTMOORS) if self.impending(slot) => v / 4,
            _ => v,
        }
    }

    /// Dead on board, low on life, or at 10 or less facing a swing of half of it, what
    /// removing or returning a creature of theirs is worth beyond its value: the creature
    /// that would kill us is the one to answer.
    pub(super) fn killer_bonus(&self, slot: L::Slot) -> i32 {
        let pressed = self.dying()
            || self.life() <= 6
            || (self.life() <= 10 && 2 * self.threat_past(None) >= self.life());
        if pressed && self.has_type(slot, Types::CREATURE) {
            20 * self.obs().derived(slot).power.quantity().max(0)
        } else {
            0
        }
    }

    /// The target spec of the bounce being cast or activated.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn bounce_spec(
        &self,
    ) -> Option<(
        &'static vellum_engine::card::TargetSpec,
        vellum_engine::card::Words,
    )> {
        let e = self.obs().stack().last()?;
        let words = e.object().map_or(vellum_engine::card::Words::NONE, |o| {
            self.obs().words_of(o.slot)
        });
        let a = e.ability_in(self.p.t)?;
        a.targets().first().map(|spec| (spec, words))
    }

    /// Whether the spell or ability being cast or activated returns a permanent to its
    /// owner's hand: Sink into Stupor, Teferi's −3, Jace's −1.
    pub(super) fn bouncing(&self) -> bool {
        self.obs().stack().last().is_some_and(|e| {
            e.controller() == self.me()
                && matches!(
                    self.p.t.def(e.card()).name,
                    names::SINK_INTO_STUPOR
                        | names::TEFERI_TIME_RAVELER
                        | names::JACE_THE_MIND_SCULPTOR
                )
        })
    }

    /// Our spell or ability's target, where the rollout policy's would be wrong: a bounce
    /// by [`Expert::bounce_value`]; removal by the ranking that chose to cast it; while the
    /// opponent's attackers are declared, an attacker, the one dealing most when the attack
    /// is lethal, else the most valuable.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn target(&self, d: &Decision<L>) -> Option<Choice> {
        if let Some(c) = self.crypt_target(d).or_else(|| self.mill_target(d)) {
            return Some(c);
        }
        // The Wandering Emperor's +1 for lethal: on the attacker that gets past the blockers.
        if let Some(e) = self.obs().stack().last()
            && e.controller() == self.me()
            && self.p.t.def(e.card()).name == names::THE_WANDERING_EMPEROR
            && let Some(pump) = self.emperor_lethal()
            && let vellum_engine::Candidates::Objects(b) = d.candidates
            && b.contains(pump)
        {
            return Some(best(d, |c| Some(i32::from(c.object()? == pump))));
        }
        // Jace, Telepath Unbound's −3: the card worth casting again.
        if let Some(e) = self.obs().stack().last()
            && e.controller() == self.me()
            && self.p.t.def(e.card()).face_name(e.face()) == JACE_TELEPATH_UNBOUND
            && let Some(ability) = e.ability()
            && self
                .p
                .t
                .def(e.card())
                .face(e.face())
                .ability(ability)
                .cost()
                .loyalty_change()
                == Some(-3)
        {
            return Some(best(d, |c| {
                let slot = c.object()?;
                Some(self.value(slot) + if self.flashback(slot) { 1000 } else { 0 })
            }));
        }
        // Swift Reconfiguration: a Vehicle Jace, Vryn's Prodigy still loots and flips.
        if let Some(e) = self.obs().stack().last()
            && e.controller() == self.me()
            && e.spell().is_some()
            && self.p.t.def(e.card()).name == names::SWIFT_RECONFIGURATION
            && matches!(d.candidates, vellum_engine::Candidates::Objects(_))
        {
            // In their combat, an attacker ranked as removal there: it is removed from combat
            // as it stops being a creature. Otherwise as the ranking that chose to cast it.
            return Some(best(d, |c| {
                let slot = c.object()?;
                Some(if self.obs().controller(slot) != self.opp() {
                    -self.value(slot)
                } else if self.is(slot, names::JACE_VRYNS_PRODIGY) {
                    0
                } else if self.attacking(slot) {
                    self.their_attack_rank(slot)
                } else {
                    self.removal_rank(names::SWIFT_RECONFIGURATION, slot)
                })
            }));
        }
        if self.bouncing() && matches!(d.candidates, vellum_engine::Candidates::Objects(_)) {
            return Some(best(d, |c| {
                let slot = c.object()?;
                let o = self.obs().object(slot);
                Some(if self.obs().controller(slot) != self.opp() {
                    -self.value(slot)
                } else if o.zone() == Zone::Battlefield {
                    self.bounce_value(slot)
                } else {
                    // A spell of theirs on the stack: what Sink into Stupor was cast against.
                    100 + self.value(slot)
                })
            }));
        }
        let turn = self.obs().turn();
        if let Some(c) = self.removal_target(d) {
            return Some(c);
        }
        if turn.active() == self.me()
            && turn.step() == TurnStep::PrecombatMain
            && self.opens_lethal()
        {
            return self.blocker_target(d);
        }
        if turn.active() == self.me() || turn.step() != TurnStep::DeclareAttackers {
            return self.dying_target(d);
        }
        // An effect that helps its target, as The Wandering Emperor's +1, is the policy's.
        if self.p.targeting().is_none_or(|(_, friendly)| friendly) {
            return None;
        }
        if !self.creatures(self.opp()).any(|s| self.attacking(s))
            || !matches!(d.candidates, vellum_engine::Candidates::Objects(_))
        {
            return None;
        }
        Some(best(d, |c| {
            let slot = c.object()?;
            Some(if self.obs().controller(slot) == self.opp() {
                self.their_attack_rank(slot)
            } else {
                -self.value(slot)
            })
        }))
    }

    /// A Mana Crypt about to kill us goes, to our own Aang's Iceberg or Teferi.
    fn crypt_target(&self, d: &Decision<L>) -> Option<Choice> {
        let crypt = self.deadly_crypt()?;
        let e = self.obs().stack().last()?;
        if e.controller() == self.me()
            && matches!(
                self.p.t.def(e.card()).name,
                names::AANGS_ICEBERG | names::TEFERI_TIME_RAVELER
            )
            && let vellum_engine::Candidates::Objects(b) = d.candidates
            && b.contains(crypt)
        {
            return Some(best(d, |c| Some(i32::from(c.object()? == crypt))));
        }
        None
    }

    /// Jace, Wielder of Mysteries' +1: "Target player mills two cards." Not the opponent while
    /// an empty library could win them the game; our own would win it for us.
    fn mill_target(&self, d: &Decision<L>) -> Option<Choice> {
        let e = self.obs().stack().last()?;
        if e.controller() != self.me()
            || self.p.t.def(e.card()).name != names::JACE_WIELDER_OF_MYSTERIES
            || !matches!(d.candidates, vellum_engine::Candidates::Options(_))
        {
            return None;
        }
        let mill_self = self.their_jace_live();
        Some(best(d, |c| match c.option() {
            Some(Opt::Player(p)) if mill_self => Some(i32::from(p == self.me())),
            Some(Opt::Player(p)) => Some(i32::from(self.p.enemies().contains(p))),
            _ => None,
        }))
    }

    /// Our removal spell's target, or our Aang's Iceberg's enters trigger's, outside their
    /// declare attackers step: by the ranking that chose to cast it
    /// ([`Expert::removal_rank`]).
    fn removal_target(&self, d: &Decision<L>) -> Option<Choice> {
        let turn = self.obs().turn();
        let e = self.obs().stack().last()?;
        let name = self.p.t.def(e.card()).name;
        if e.controller() != self.me()
            || !(e.spell().is_some() || name == names::AANGS_ICEBERG)
            || !REMOVAL.contains(&name)
            || (turn.active() != self.me() && turn.step() == TurnStep::DeclareAttackers)
            || !matches!(d.candidates, vellum_engine::Candidates::Objects(_))
        {
            return None;
        }
        Some(best(d, |c| {
            let slot = c.object()?;
            Some(if self.obs().controller(slot) == self.opp() {
                self.removal_rank(name, slot)
            } else {
                -self.value(slot)
            })
        }))
    }

    fn attacking(&self, slot: L::Slot) -> bool {
        let o = self.obs().object(slot);
        o.zone() == Zone::Battlefield
            && self.obs().controller(slot) == self.opp()
            && o.is_attacking()
    }

    /// In their combat, what removing their permanent in `slot` is worth: a lethal attack's
    /// attackers first, the ones dealing most; in an attack for half our life, any attacker;
    /// otherwise its value, and an attacker also what it would kill of our planeswalkers, so
    /// that a harmless attacker does not draw the answer a bigger threat needs.
    fn their_attack_rank(&self, slot: L::Slot) -> i32 {
        let v = self.value(slot);
        if !self.attacking(slot) {
            return v;
        }
        let power = |s: L::Slot| self.obs().derived(s).power.quantity_i64().max(0);
        let stack_power = |s: L::Slot| {
            let mult = i64::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i64::MAX);
            power(s).saturating_mul(mult)
        };
        let damage: i64 = self
            .creatures(self.opp())
            .filter(|&s| {
                self.attacking(s) && self.obs().object(s).attacked_planeswalker().is_none()
            })
            .map(stack_power)
            .fold(0i64, i64::saturating_add);
        if damage >= self.life() {
            let bonus = 1000 * crate::bounded::quantity(stack_power(slot));
            return 100_000i32.saturating_add(bonus).saturating_add(v);
        }
        if 2i64.saturating_mul(damage) >= self.life()
            && self.obs().object(slot).attacked_planeswalker().is_none()
        {
            return 100_000i32.saturating_add(v);
        }
        let walker = self
            .obs()
            .object(slot)
            .attacked_planeswalker()
            .filter(|&w| {
                let loyalty = self.obs().object(w).counters().loyalty.quantity_i64();
                self.has_type(w, Types::PLANESWALKER) && loyalty > 0 && stack_power(slot) >= loyalty
            });
        v.saturating_add(walker.map_or(0, |w| self.value(w)))
    }

    /// Before combat, when removing blockers opens lethal, a harmful effect's target is one of
    /// those blockers.
    fn blocker_target(&self, d: &Decision<L>) -> Option<Choice> {
        let (_, friendly) = self.p.targeting()?;
        // Not Oust: its 3 life can be the 3 they survive at.
        let oust = self
            .obs()
            .stack()
            .last()
            .is_some_and(|e| self.p.t.def(e.card()).name == names::OUST);
        if friendly || oust || !matches!(d.candidates, vellum_engine::Candidates::Objects(_)) {
            return None;
        }
        Some(best(d, |c| {
            let slot = c.object()?;
            Some(if self.obs().controller(slot) != self.opp() {
                -self.value(slot)
            } else if self.lethal_blocker(slot) {
                1000 + self.value(slot)
            } else {
                self.value(slot)
            })
        }))
    }

    /// Dead on board, a harmful effect's target is the creature that would kill us.
    fn dying_target(&self, d: &Decision<L>) -> Option<Choice> {
        let (_, friendly) = self.p.targeting()?;
        if friendly
            || !self.dying()
            || !matches!(d.candidates, vellum_engine::Candidates::Objects(_))
        {
            return None;
        }
        Some(best(d, |c| {
            let slot = c.object()?;
            let o = self.obs().object(slot);
            Some(if self.obs().controller(slot) != self.opp() {
                -self.value(slot)
            } else if o.zone() == Zone::Battlefield && self.has_type(slot, Types::CREATURE) {
                self.value(slot) + 40 * self.obs().derived(slot).power.quantity().max(0)
            } else {
                self.value(slot)
            })
        }))
    }

    /// Permanents to untap, as Time Spiral's "You untap up to six lands": ours only.
    pub(super) fn choose_up_to(&self, d: &Decision<L>) -> Option<Choice> {
        if d.prompt.purpose != Purpose::Untap {
            return None;
        }
        Some(best(d, |c| match c.option() {
            Some(Opt::Object(s)) if self.obs().controller(s) == self.me() => {
                Some(1 + self.value(s))
            }
            Some(Opt::Object(_)) => None,
            _ => Some(0),
        }))
    }

    /// A fateseal, as Jace, the Mind Sculptor's +2: put the top card on the bottom when it is
    /// one the opponent would want, or one we would not. An explore, as a Map's: put the
    /// revealed card into the graveyard only if it is not worth drawing.
    pub(super) fn yes_no(&self, d: &Decision<L>) -> Option<Choice> {
        let player = match d.prompt.purpose {
            // The card looked at is the top of a library: ours, as a shared one is, a teammate's
            // or theirs.
            Purpose::Fateseal => self.whose(d.about.min(|slot| slot)?),
            Purpose::Explore => self.me(),
            _ => return None,
        };
        let &top = self.obs().library(player).last()?;
        let worth = self.p.in_hand(top);
        let away = if self.p.friends.contains(player) {
            worth < DRAW_MIN
        } else {
            worth >= DRAW_MIN
        };
        let want = if away { Opt::Yes } else { Opt::No };
        Some(best(d, |c| Some(i32::from(c.option() == Some(want)))))
    }

    /// Thieving Skydiver's kicker X: the least that reaches the best artifact worth taking.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn x(&self, d: &Decision<L>) -> Option<Choice> {
        let e = self.obs().stack().last()?;
        if self.p.t.def(e.card()).name != names::THIEVING_SKYDIVER {
            return None;
        }
        let want = self
            .artifacts(self.opp())
            .max_by_key(|&s| self.value(s))
            .and_then(|s| self.obs().card(s))
            .map_or(1, |c| self.p.t.def(c).front().cost.mana_value().max(1));
        Some(best(d, |c: Candidate<L>| match c.option() {
            Some(Opt::Number(n)) if n.quantity_i64() >= i64::from(want) => Some(-n.quantity()),
            Some(Opt::Number(n)) => Some(n.quantity() - 1000),
            _ => None,
        }))
    }
}
