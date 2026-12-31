//! The "one or more" abilities that already triggered on the event in progress.
//!
//! Permanents that become tapped together, or creatures or players dealt damage together, are
//! tapped or damaged one after another by the engine, and are one event to an ability that says
//! "one or more" (see [CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
//! Such an ability is matched as each permanent changes, and this store keeps it from triggering
//! again until the event ends. An event may outlast a question, as the payment of a cost that
//! asks which creature to tap next does, so the state keeps it. It is empty in a game with no
//! such ability.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//!
//! Implements: none. The rules' trigger module declares CR 603.2.

use std::hash::{Hash, Hasher};

use crate::bitboard::Bitboard;
use crate::event::{EventKind, Listens};
use crate::fit::{Misfit, room};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Queue, Small};
use crate::relayout::{Relayout, queue};
use crate::state::{AbilityRef, ObjectRef, State, TriggeredAbility};
use crate::table::GameTable;

/// The abilities [`Small`] has room for; one more continues the game in [`crate::Large`].
const ROWS: usize = 4;

type Fired<L> = AbilityRef<L, TriggeredAbility>;

/// One time that an ability triggered on the event in progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Time<L: Layout> {
    of: Fired<L>,
    /// The player whose part of the event it triggered on, for an ability that triggers once for
    /// each: "whenever one or more creatures deal damage to a player".
    player: Option<Seat>,
}

impl<L: Layout> Hash for Time<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.of.hash(h);
        if let Some(player) = self.player {
            player.hash(h);
        }
    }
}

impl<L: Layout> Relayout for Time<L> {
    type In<M: Layout> = Time<M>;

    fn relayout<M: Layout>(&self) -> Time<M> {
        Time {
            of: self.of.relayout(),
            player: self.player,
        }
    }
}

/// The abilities that triggered on the event in progress, one entry for each time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FiredTogether<L: Layout> {
    rows: L::Queue<Time<L>, ROWS>,
    /// How the permanent being tapped now becomes tapped ([`State::set_taps`]).
    /// [`Taps::Alone`] between decisions.
    taps: Taps,
    /// Whether the event goes on through the instructions carried out now, as each player's part
    /// of one simultaneous action does. Never set between decisions.
    held: bool,
    /// Whether several sources are dealing damage at the same time, so that what a player loses
    /// to each is no event of its own ([`State::set_losses_summed`]). Never set between decisions.
    summed: bool,
}

impl Copy for FiredTogether<Small> {}

/// How a permanent becomes tapped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Taps {
    /// By itself, as an event of its own.
    #[default]
    Alone,
    /// Together with others, as part of the event in progress.
    Together,
    /// As a creature declared as an attacker (see CR 508.1f), together with the others.
    Attacking,
}

/// Nothing while no ability is kept, as in every game with no such ability.
impl<L: Layout> Hash for FiredTogether<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if !self.rows.is_empty() {
            5u8.hash(h);
            self.rows.hash(h);
        }
    }
}

impl<L: Layout> FiredTogether<L> {
    /// The kinds of event whose abilities the store keeps.
    pub const KINDS: Listens = Listens::event(EventKind::TappedTogether)
        .union(Listens::event(EventKind::ExcessDamage))
        .union(Listens::event(EventKind::DealtDamage))
        .union(Listens::event(EventKind::LifeLostExactly));

    /// The sources of the abilities that triggered on the event in progress.
    pub(crate) fn names(&self) -> Bitboard<L::Slot> {
        (self.rows.iter())
            .filter_map(|row| row.of.source)
            .map(|source| source.slot)
            .collect()
    }

    pub(crate) fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "abilities that triggered on one event",
            self.rows.len(),
            <M::Queue<Time<M>, ROWS> as Queue<_>>::CAPACITY,
        )
    }

    /// Its invariant: empty in a game with no ability it is for.
    pub(crate) fn check(&self, t: &GameTable) -> Result<(), Violation> {
        check(
            self.rows.is_empty() || t.listens_anywhere().intersects(Self::KINDS),
            "an ability kept as triggered in a game with no \"one or more\" ability it is for",
            None,
        )
    }
}

impl<L: Layout> Relayout for FiredTogether<L> {
    type In<M: Layout> = FiredTogether<M>;

    fn relayout<M: Layout>(&self) -> FiredTogether<M> {
        FiredTogether {
            rows: queue(self.rows.as_slice(), Relayout::relayout),
            taps: self.taps,
            held: self.held,
            summed: self.summed,
        }
    }
}

impl<L: Layout> State<L> {
    /// How many times the ability has triggered on the event in progress, or on `player`'s part of
    /// it: more than once only where an object has two abilities that nothing tells apart, as two
    /// emblems are.
    pub fn fired_together(&self, of: &Fired<L>, player: Option<Seat>) -> usize {
        let rows = self.fired_together.rows.iter();
        rows.filter(|row| row.of == *of && row.player == player)
            .count()
    }

    /// Notes of `to`, the tokens split off the stack `from`, which abilities of the stack already
    /// triggered on the event in progress: each token's did.
    pub(crate) fn split_fired_together(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
    ) -> Result<(), Full> {
        for i in 0..self.fired_together.rows.len() {
            let mut row = self.fired_together.rows.as_slice()[i];
            if row.of.source == Some(from) {
                row.of.source = Some(to);
                self.fired_together.rows.push(row)?;
            }
        }
        Ok(())
    }

    /// Notes that the ability triggered on the event in progress, or on `player`'s part of it.
    pub fn note_fired_together(&mut self, of: Fired<L>, player: Option<Seat>) -> Result<(), Full> {
        self.fired_together.rows.push(Time { of, player })
    }

    /// Ends the event in progress, unless it is held ([`State::hold_event`]): what happens next
    /// is another event. With nothing kept, one length test.
    #[inline]
    pub fn end_event(&mut self) {
        if !self.fired_together.rows.is_empty() && !self.fired_together.held {
            self.fired_together.rows = Default::default();
        }
    }

    /// Begins an event of its own in the middle of another, as a mana ability activated while a
    /// cost is paid is, and returns the outer one for [`State::resume_event`].
    #[must_use]
    pub fn begin_event_within(&mut self) -> FiredTogether<L> {
        std::mem::take(&mut self.fired_together)
    }

    /// Goes on with the event that [`State::begin_event_within`] left.
    pub fn resume_event(&mut self, outer: FiredTogether<L>) {
        self.fired_together = outer;
    }

    /// Has the event in progress go on through several instructions, or lets it end again, and
    /// returns what was set before.
    pub fn hold_event(&mut self, held: bool) -> bool {
        std::mem::replace(&mut self.fired_together.held, held)
    }

    /// Whether the event in progress goes on through the instructions carried out now
    /// ([`State::hold_event`]).
    pub fn holds_event(&self) -> bool {
        self.fired_together.held
    }

    /// Whether the life each player loses now is part of a total that is matched once all of it
    /// is lost ([`State::set_losses_summed`]).
    pub fn losses_summed(&self) -> bool {
        self.fired_together.summed
    }

    /// Says whether the life each player loses from here on is part of one total, as what several
    /// sources deal at the same time is.
    pub fn set_losses_summed(&mut self, summed: bool) {
        self.fired_together.summed = summed;
    }

    /// Whether the permanent being tapped becomes tapped together with others.
    pub fn taps_together(&self) -> bool {
        self.fired_together.taps != Taps::Alone
    }

    /// Whether the permanent being tapped becomes tapped because it is declared as an attacker.
    pub fn taps_attackers(&self) -> bool {
        self.fired_together.taps == Taps::Attacking
    }

    /// Says how the permanents tapped from here on become tapped. One tapped alone is an event of
    /// its own, and the others are part of the event in progress.
    pub fn set_taps(&mut self, taps: Taps) {
        self.fired_together.taps = taps;
    }
}
