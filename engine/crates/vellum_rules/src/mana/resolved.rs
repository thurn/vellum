//! What a mana ability of a permanent produced as it resolved, for the abilities that trigger on
//! that ([`crate::card::ManaEvent::AbilityResolves`]): an activated one, whatever its cost,
//! and the triggered ones that add mana as a permanent is tapped for mana. Every game without
//! such a trigger pays one test of its listeners for each activation. An ability that triggers on a
//! player activating a mana ability ([`crate::card::Act::ActivatesMana`]) is told of it here too. So is
//! a triggered mana ability that does more once its mana is added ([`Then`]).
//!
//! Implements: none. The modules around it declare the rules of mana abilities (see CR 605).

use crate::card::ManaColor;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::KINDS;
use crate::replacement::event::EventKind;
use crate::state::{Count, ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_card::{Span, Types};
use vellum_kernel::Number as _;

use super::changes::{self, Then};
use crate::replacement::event::Sink;

/// A triggered mana ability of a permanent that a tap for mana makes trigger.
pub(super) struct Addition<L: Layout> {
    /// The permanent with the ability.
    pub(super) source: ObjectRef<L>,
    /// How much mana it adds.
    pub(super) amount: u64,
    /// The kind of mana the tap has to produce for it, if it asks for one.
    pub(super) produced: Option<ManaColor>,
}

/// One activated mana ability as it is paid for and resolves, in a game that listens for that.
pub(super) struct Resolving<L: Layout> {
    player: Seat,
    additions: Vec<Addition<L>>,
    /// The player's unspent mana of each kind before the ability resolved.
    before: [u64; KINDS],
    /// What the ability produced, once it has ([`Resolving::produced`]).
    made: Option<[u64; KINDS]>,
    /// What the triggered mana abilities do after they add their mana.
    then: Vec<Then<L>>,
}

/// Whether an ability of the game triggers on a mana ability resolving.
#[inline]
pub(super) fn heard(t: &GameTable) -> bool {
    t.listens_anywhere().hears(EventKind::ManaAbilityResolved)
}

/// Begins to watch `player` activate a mana ability of the permanent in `slot`, before its cost is
/// paid, which may move the permanent. `tapped` says whether the cost has {T}. Every activation of a
/// mana ability of a permanent comes here exactly once, so this is where abilities trigger on it.
#[inline]
pub(super) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    tapped: bool,
) -> Result<Option<Box<Resolving<L>>>, Full> {
    if t.can(Capability::WatchesManaActivations) {
        crate::stack::trigger::mana_ability_activated(s, t, player, slot, tapped)?;
        if tapped {
            note_land_tapped(s, t, player, slot)?;
        }
    }
    let changed = tapped && t.can(Capability::ManaChanges) && s.has_mana_changes();
    if !heard(t) && !changed {
        return Ok(None);
    }
    Ok(begin_cold(s, t, player, slot, tapped, changed))
}

/// Counts the permanent in `slot` among the lands `player` tapped for mana this turn, if it is a
/// land and a card of the game asks ([`Count::LandsTappedForMana`]). To tap a permanent for mana is
/// to activate its mana ability with {T} in the cost (see CR 106.12), so one that adds no mana
/// counts, and so does a land that the cost also sacrifices.
fn note_land_tapped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    if t.tally_place(Count::LandsTappedForMana, Span::ThisTurn)
        .is_some()
        && s.types(t, slot).contains(Types::LAND)
    {
        s.count(t, Count::LandsTappedForMana, player)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn begin_cold<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    tapped: bool,
    changed: bool,
) -> Option<Box<Resolving<L>>> {
    let then = if changed {
        changes::thens(s, t, (player, slot))
    } else {
        Vec::new()
    };
    if !heard(t) && then.is_empty() {
        return None;
    }
    Some(Box::new(Resolving {
        player,
        then,
        additions: changes::additions(s, t, (player, slot), tapped),
        before: unspent(s, player),
        made: None,
    }))
}

/// What `player` had before a mana ability resolved that its cost tapped a permanent for, if an
/// ability of the game triggers on a permanent being tapped for mana: [`tapped`] reads from it
/// what the ability produced.
#[inline]
pub(super) fn before_tap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    tapped: bool,
) -> Option<[u64; KINDS]> {
    (tapped && t.listens_anywhere().hears(EventKind::TappedForMana)).then(|| unspent(s, player))
}

/// The kinds of mana a tapped permanent produced, a bit for each: those `player` has more of than
/// `before` beyond the `added` mana, which another object's triggered mana ability added and the
/// permanent did not produce (see [CR 605.1b]).
///
/// [CR 605.1b]: https://yawgatog.com/resources/magic-rules/#R6051b
#[inline]
pub(super) fn produced_since<L: Layout>(
    s: &State<L>,
    player: Seat,
    before: [u64; KINDS],
    added: [u64; KINDS],
) -> u8 {
    let now = unspent(s, player);
    (0..KINDS)
        .filter(|&k| now[k] > before[k].saturating_add(added[k]))
        .fold(0, |kinds, k| kinds | 1 << k)
}

/// The unspent mana of each kind that `player` has, whatever restricts it.
fn unspent<L: Layout>(s: &State<L>, player: Seat) -> [u64; KINDS] {
    let player = s.player(player);
    let mut mana = player
        .mana()
        .amounts()
        .map(|n| u64::try_from(n.to_i64()).unwrap_or(0));
    for unit in player.remembered_mana() {
        mana[unit.color.index()] += 1;
    }
    mana
}

impl<L: Layout> Resolving<L> {
    /// Leaves out what the triggered mana abilities do after their mana, for a payment whose plan
    /// has none of them trigger: a permanent that the payment tapped first may have met the "if" of
    /// one since, which paying in the other order avoids.
    #[must_use]
    pub(super) fn with_no_more(mut self: Box<Self>) -> Box<Self> {
        self.then = Vec::new();
        self
    }

    /// Notes what the ability has produced, before other effects add mana to it.
    #[cold]
    pub(super) fn produced(&mut self, s: &State<L>) {
        let now = unspent(s, self.player);
        self.made = Some(std::array::from_fn(|k| {
            now[k].saturating_sub(self.before[k])
        }));
    }

    /// Matches the ability of `source` having resolved, with what it is known to have produced or
    /// what the player has more of now, and then the triggered mana abilities it made trigger.
    #[cold]
    #[inline(never)]
    pub(super) fn finish(
        mut self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        if self.made.is_none() {
            self.produced(s);
        }
        let made = self.made.unwrap_or_default();
        self.finish_with(s, t, sink, source, made)
    }

    /// [`Resolving::finish`] for an ability that produced `made`.
    #[cold]
    #[inline(never)]
    pub(super) fn finish_with(
        self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        source: ObjectRef<L>,
        made: [u64; KINDS],
    ) -> Result<(), Full> {
        let kinds = (0..KINDS)
            .filter(|&k| made[k] > 0)
            .fold(0, |kinds, k| kinds | 1 << k);
        let total = made.into_iter().fold(0, u64::saturating_add);
        self.finish_with_total(s, t, sink, source, total, kinds)
    }

    /// [`Resolving::finish_with_total`] before the mana is added, where [`additions_of_kinds`]
    /// matches the additions that ask for a kind of mana once its player has chosen the kinds. It
    /// finds none for a permanent that has paid for its own ability, so for that one the `kinds`
    /// that are known already are matched here.
    #[cold]
    #[inline(never)]
    pub(super) fn begin_product(
        self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        source: ObjectRef<L>,
        total: u64,
        kinds: u8,
    ) -> Result<(), Full> {
        let kinds = if s.is_current(source) { 0 } else { kinds };
        self.finish_with_total(s, t, sink, source, total, kinds)
    }

    /// [`Resolving::finish`] for an ability that produces `total` mana of these `kinds`.
    #[cold]
    #[inline(never)]
    pub(super) fn finish_with_total(
        self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        source: ObjectRef<L>,
        total: u64,
        kinds: u8,
    ) -> Result<(), Full> {
        if heard(t) {
            crate::stack::trigger::mana_ability_resolved(s, t, source, total)?;
        }
        // Mana abilities trigger on a tap for mana only when it produces some (see CR 106.12a).
        if total > 0 {
            for one in self.additions.into_iter().filter(|_| heard(t)) {
                if s.is_current(one.source)
                    && (one.produced).is_none_or(|color| kinds & (1 << color.index()) != 0)
                {
                    crate::stack::trigger::mana_ability_resolved(s, t, one.source, one.amount)?;
                }
            }
            for then in self.then {
                // One sacrificed for the cost is gone by the time the mana is made.
                if then.is_there(s) {
                    then.carry_out(s, t, sink)?;
                }
            }
        }
        Ok(())
    }
}

/// Matches the triggered mana abilities that ask for a kind of mana which the tap of `source`
/// produced, where that was known only once its player had chosen the kinds.
#[cold]
#[inline(never)]
pub(super) fn additions_of_kinds<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (source, player): (ObjectRef<L>, Seat),
    kinds: u8,
) -> Result<(), Full> {
    if !s.is_current(source) {
        return Ok(());
    }
    for one in changes::additions(s, t, (player, source.slot), true) {
        if (one.produced).is_some_and(|color| kinds & (1 << color.index()) != 0) {
            crate::stack::trigger::mana_ability_resolved(s, t, one.source, one.amount)?;
        }
    }
    Ok(())
}
