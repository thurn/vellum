//! Beholding ([`CostPart::Behold`]): one card in the player's hand or permanent they control,
//! picked from both together. A card is revealed and stays in the hand; a permanent is only
//! chosen, and nothing happens to it.
//!
//! Implements: CR 701.4
//!
//! [CR 701.4a](https://yawgatog.com/resources/magic-rules/#R7014a): "“Behold a [quality]” means
//! “Reveal a [quality] card from your hand or choose a [quality] permanent you control on the
//! battlefield.”"
//!
//! The quality is tested here and never again, so "if a Dragon was beheld" asks only whether the
//! cost was paid ([`vellum_card::Condition::Paid`]).

use crate::bitboard::Bitboard;
use crate::card::{Chosen, CostAction, CostPart, Filter, Measure, Prompt, Purpose, Words};
use crate::decision::{Candidates, Decision, DecisionKind};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Event, Sink};
use crate::state::{CastStep, Casting, Pending, StackEntry, State, Zone};
use crate::table::{Capability, GameTable};

use super::eligibility::candidates_through;
use super::{Paid, itself, part_paid, step, top};

/// The quality the casting `c`, at [`CastStep::Objects`], beholds, if that is the part it pays:
/// one test of the table in a game whose spells need no permanent to cast
/// ([`CostPart::requires_permanent`]).
#[inline]
pub(super) fn quality<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<&'static Filter> {
    if t.can(Capability::UsesPermanentToCast) {
        quality_paid(s, t, entry, c)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn quality_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<&'static Filter> {
    if let Some(Paid::Part(CostPart::Behold(quality))) = part_paid(s, t, entry, c, step(c).part) {
        Some(quality)
    } else {
        None
    }
}

/// The quality the caster is beholding now and the words it is read through, for its prompt.
pub fn quality_being_beheld<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(&'static Filter, Words)> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if !matches!(c.step, CastStep::Objects(_)) {
        return None;
    }
    let entry = top(s);
    quality(s, t, entry, c).map(|quality| (quality, s.entry_words(entry)))
}

/// The objects `player` may behold: the cards in their hand and the permanents they control
/// with the quality, never `itself`, the card whose cost it is.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    quality: &Filter,
    words: Words,
) -> Bitboard<L::Slot> {
    let within = |zone| {
        let chosen = Chosen {
            zone,
            filter: *quality,
            other: true,
            measure: Measure::Count(1),
        };
        candidates_through(s, t, player, itself, CostAction::Reveal, &chosen, words)
    };
    within(Zone::Hand) | within(Zone::Battlefield)
}

/// Whether `player` has an object to behold (see CR 118.3).
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    quality: &Filter,
    words: Words,
) -> bool {
    !candidates(s, t, player, itself, quality, words).is_empty()
}

/// The question of which object to behold.
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    quality: &Filter,
) -> Decision<L> {
    let entry = top(s);
    let able = candidates(s, t, c.player, itself(entry), quality, s.entry_words(entry));
    Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse(s, able)),
        prompt: Prompt::new(Purpose::Behold).most(1),
        about: Bitboard::EMPTY,
        filter: None,
    }
}

/// Beholds the object chosen and goes on with the cost's other parts.
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let slot = object.expect("an object to behold");
    if s.object(slot).zone() == Zone::Hand {
        s.reveal(sink, c.player, slot);
    } else if sink.records() {
        // Nothing happens to a permanent, so only this tells the other player which it was.
        sink.note(Event::PermanentAffected {
            object: s.object_ref(slot),
            controller: c.player,
            source_controller: c.player,
            impact: None,
        });
    }
    let next = step(&c).part + 1;
    super::pay(s, t, sink, c, next)
}
