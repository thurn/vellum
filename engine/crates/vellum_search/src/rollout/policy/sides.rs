//! Who is on the deciding player's side in a game with teams. A test of whose a permanent is
//! means one of three things. What the player may use or pay with is their own
//! ([`Policy::me`]), what they help or protect is their team's ([`Policy::friends`]), and what
//! they hurt or fear is their opponents' ([`Policy::enemies`]). Without teams a player's only
//! friend is themself, and the first two are the same.

use vellum_engine::card::{Players, SpecIx, TargetTone};
use vellum_engine::state::Pending;
use vellum_engine::{Layout, PlayerSet, Seat, State};

use super::{Policy, whose};

impl<L: Layout> Policy<'_, L> {
    /// Whether the deciding player or a teammate controls the object in `slot`, so that they
    /// want to help it. Anything else an opponent controls.
    #[inline]
    pub(crate) fn ours(&self, slot: L::Slot) -> bool {
        self.friends.contains(self.obs.controller(slot))
    }

    /// Whether the deciding player or a teammate owns the card in `slot`.
    pub(crate) fn owned_by_us(&self, slot: L::Slot) -> bool {
        (self.obs.object(slot).owner()).is_some_and(|owner| self.friends.contains(owner))
    }

    /// Whether the card in `slot` is in a zone of the deciding player's or a teammate's.
    pub(crate) fn in_our_zone(&self, slot: L::Slot) -> bool {
        self.friends.any(|friend| self.obs.holds(friend, slot))
    }

    /// The opponents still in the game, whom the policy hurts. They are worked out where they are
    /// asked for, because most decisions of a rollout never ask.
    #[inline]
    pub(crate) fn enemies(&self) -> PlayerSet {
        self.obs.shown().opponents_of(self.me)
    }

    /// Whether it is the deciding player's turn, which is also their teammates' where teams
    /// share their turns (see CR 805.4a).
    #[inline]
    pub(crate) fn on_turn(&self) -> bool {
        self.obs.shown().is_active(self.me)
    }

    /// The opponent harmful effects and attacks aim at when nothing better decides
    /// ([`crate::threat::leader`]): the only opponent in a game of two.
    #[inline]
    pub(crate) fn leader(&self) -> Seat {
        match self.enemies().sole() {
            Some(only) => only,
            None => crate::threat::leader_of_several(self.values, self.obs, self.me),
        }
    }

    /// Whether the effect on top of the stack helps the target being chosen for it, which can be
    /// another than its first: "Target creature you control fights target creature you don't
    /// control" would otherwise have a teammate's creature fight. None where the first target's
    /// effect is unknown. Any later one that isn't known to be helped is taken to be harmed.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the top stack entry"
    )]
    pub(in crate::rollout) fn helps_this_target(&self) -> Option<bool> {
        let entry = self.obs.stack().last()?;
        let ability = entry.ability_in(self.t)?;
        let at = match self.obs.shown().pending() {
            Pending::Casting(cast) => cast.spec,
            _ => SpecIx::default(),
        };
        let spec = ability.targets().get(at.index())?;
        if matches!(whose(&spec.filter), Some(Players::You)) {
            return Some(true);
        }
        let face = self.t.def(entry.card()).face(entry.face());
        match ability.target_tone(at, Some(face)) {
            Some(tone) => Some(tone == TargetTone::Beneficial),
            None => (at.index() > 0).then_some(false),
        }
    }
}

/// Whether an opponent of `me` controls the object in `slot`, for code that has no [`Policy`].
#[inline]
pub(crate) fn hostile<L: Layout>(s: &State<L>, me: Seat, slot: L::Slot) -> bool {
    s.are_opponents(me, s.controller(slot))
}
