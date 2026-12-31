//! The rollout policy's timing for saddle and station, and which creatures pay
//! for them and for crew.

use crate::bounded::Quantity as _;
use vellum_engine::card::{Ability, Act, Node, Purpose, TriggerEvent, Types};

use vellum_engine::bitboard::Bitboard;
use vellum_engine::filter::Filter;
use vellum_engine::table::Capability;
use vellum_engine::{Layout, TurnStep};

use super::Policy;

/// The score of a saddle or station activation the policy takes: an ordinary activation's.
const ACTIVATE: i32 = 15;

impl<L: Layout> Policy<'_, L> {
    /// The score of activating `a`, a saddle or station ability of the permanent in `slot`, or
    /// `None` for any other ability. A Mount saddles only in its controller's first main
    /// phase, when it can attack this turn and has an attack trigger that asks whether it is
    /// saddled. A Spacecraft stations in the second main phase, after its creatures have
    /// attacked, and in the first only with a creature that could not attack anyway. Neither
    /// taps the seat's last untapped creature when the creatures an opponent controls could
    /// then attack for lethal damage. Each reads only what every player sees.
    #[cold]
    #[inline(never)]
    pub(super) fn mount_worth(&self, slot: L::Slot, a: &Ability) -> Option<i32> {
        let saddle = a.saddle_value().is_some();
        if !saddle && !a.is_station() {
            return None;
        }
        let step = self.obs.turn().step();
        let timely = if saddle {
            let o = self.obs.object(slot);
            step == TurnStep::PrecombatMain
                && !o.is_tapped()
                && !o.is_summoning_sick()
                && self.attack_reads_saddled(slot)
        } else {
            step == TurnStep::PostcombatMain
                || (step == TurnStep::PrecombatMain && self.sick_creatures(slot) > 0)
        };
        Some(if timely && !self.leaves_no_blocker(slot) {
            ACTIVATE
        } else {
            0
        })
    }

    /// The score of tapping the creature in `slot` to pay a station cost: the most counters it
    /// gives, its power or what a rule has it station with instead, and before that a creature
    /// that could not attack this turn.
    pub(crate) fn station_pick(&self, slot: L::Slot) -> i32 {
        let known = self.obs.derived(slot);
        let power = vellum_engine::stations_by_now(self.obs.shown(), self.t, slot)
            .number(known.power.quantity_i64(), known.toughness.quantity_i64());
        let power = i32::try_from(power.clamp(0, 1000)).unwrap_or(0);
        let sick = self.obs.object(slot).is_summoning_sick();
        power + if sick { 1000 } else { 0 }
    }

    /// The score of tapping the creature in `slot` to pay a crew or a saddle cost, which `purpose`
    /// tells apart: the least
    /// valuable first. A creature that a rule has crew with more than its power
    /// ([`vellum_engine::crew_power`]) comes earlier by what that power is worth, because it
    /// pays the cost that a larger creature would otherwise be tapped for. A spell's cost asked the
    /// same way, teamwork's, takes no more than the power, and a creature that triggers on it first.
    pub(crate) fn crew_pick(&self, slot: L::Slot, purpose: Purpose) -> i32 {
        if self.gains_from_teamwork(slot) {
            return crate::bounded::WORTH;
        }
        let purpose = if self.casts() {
            Purpose::TapCost
        } else {
            purpose
        };
        let crews = vellum_engine::crew_power(self.obs.shown(), self.t, slot, purpose);
        let power = self.obs.derived(slot).power.quantity_i64().max(0);
        let more = i64::try_from(crews).unwrap_or(i64::MAX) - power;
        let more = i32::try_from(more.clamp(-100, 100)).unwrap_or(0);
        (self.weights.power.saturating_mul(more)).saturating_sub(self.value(slot))
    }

    /// Whether what is on top of the stack is a spell, rather than an ability being activated.
    fn casts(&self) -> bool {
        (self.obs.shown().stack().last()).is_some_and(|entry| entry.spell().is_some())
    }

    /// Whether the creature in `slot` triggers as it is tapped for the teamwork cost of the spell
    /// being cast. One test in a game with no such card.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the abilities printed on the face of the permanent up"
    )]
    pub(crate) fn gains_from_teamwork(&self, slot: L::Slot) -> bool {
        self.t.can(Capability::WatchesTeamwork)
            && self.casts()
            && self.obs.card(slot).is_some_and(|card| {
                let face = self.t.def(card).face(self.obs.object(slot).face());
                face.abilities.iter().any(|ability| {
                    ability.trigger().is_some_and(|trigger| {
                        matches!(trigger.event, TriggerEvent::Acts(acts)
                            if acts.has(Act::TapsForTeamwork))
                    })
                })
            })
    }

    /// Whether the permanent in `slot` has an attack trigger that asks whether a permanent is
    /// saddled.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the abilities printed on the face of the permanent up"
    )]
    fn attack_reads_saddled(&self, slot: L::Slot) -> bool {
        let Some(card) = self.obs.card(slot) else {
            return false;
        };
        let face = self.t.def(card).face(self.obs.object(slot).face());
        face.abilities.iter().any(|ability| {
            let attacks = ability
                .trigger()
                .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Attacks));
            let mut reads = false;
            ability.walk(&mut |node| reads |= matches!(node, Node::Filter(Filter::Saddled)));
            attacks && reads
        })
    }

    /// The untapped creatures the seat controls, other than the one in `slot`, that it could
    /// not attack with this turn.
    fn sick_creatures(&self, slot: L::Slot) -> usize {
        self.untapped_creatures(slot)
            .filter(|&other| self.obs.object(other).is_summoning_sick())
            .count()
    }

    /// The untapped creatures the seat controls, other than the one in `slot`.
    fn untapped_creatures(&self, slot: L::Slot) -> impl Iterator<Item = L::Slot> + '_ {
        self.obs
            .battlefield()
            .iter()
            .copied()
            .filter(move |&other| {
                other != slot
                    && self.obs.controller(other) == self.me
                    && !self.obs.object(other).is_tapped()
                    && self.obs.derived(other).types.intersects(Types::CREATURE)
            })
    }

    /// Whether paying would leave the seat no untapped creature to block with while the
    /// creatures its opponents control have power enough to deal it lethal damage.
    fn leaves_no_blocker(&self, slot: L::Slot) -> bool {
        let state = self.obs.shown();
        let spare: Bitboard<L::Slot> = self.untapped_creatures(slot).collect();
        if state.each_token(spare).several() {
            return false;
        }
        let theirs: Bitboard<L::Slot> = (self.obs.battlefield().iter().copied())
            .filter(|&other| {
                self.obs.controller(other) != self.me
                    && self.obs.derived(other).types.intersects(Types::CREATURE)
            })
            .collect();
        let power = |other| self.obs.derived(other).power.quantity_i64().max(0);
        let threat = state
            .each_token(theirs)
            .sum(|other| power(other).unsigned_abs());
        i64::try_from(threat).unwrap_or(i64::MAX) >= self.obs.player(self.me).life().quantity_i64()
    }
}
