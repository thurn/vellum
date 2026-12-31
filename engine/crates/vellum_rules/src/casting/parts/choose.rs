//! "Choose a creature you control or a warped creature card you own in exile"
//! ([`CostPart::Choose`]): one object chosen as a cost is paid, which paying it does nothing to.
//! A card chosen in the payer's hand is revealed, as "choose a creature you control or reveal a
//! creature card from your hand" says, and stays there.
//!
//! Implements: none. Pays a part the parent module declares.
//!
//! The spell remembers the one chosen, which its effect reads as it resolves
//! ([`super::paid::record_paid`]). It is no target, so nothing that keeps a permanent from being
//! targeted keeps it from being chosen.

use crate::bitboard::Bitboard;
use crate::card::{Chosen, CostPart, Filter, Measure, Objects, Words};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// The one object the part asks for, as the steps that pay a part with objects count it. Which
/// objects may be chosen is [`candidates`].
pub(super) static ONE: Chosen = Chosen {
    zone: Zone::Battlefield,
    filter: Filter::Any,
    other: false,
    measure: Measure::Count(1),
};

/// The objects `player` may choose for a part that names `objects`, read through `words`: never
/// `itself`, the spell being cast. The definition check holds `objects` to those of one zone
/// ([`Objects::All`]) and to two such sets together ([`Objects::And`]).
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    objects: &Objects,
    words: Words,
) -> Bitboard<L::Slot> {
    if let Objects::And(one, other) = objects {
        return candidates(s, t, player, itself, one, words)
            | candidates(s, t, player, itself, other, words);
    }
    let Objects::All { zone, filter } = objects else {
        unreachable!("the definition check refuses other objects to choose");
    };
    s.in_zone(*zone)
        .filter(|slot| slot != itself && filter.matches(s, t, slot, player, &words))
}

/// The objects a part names, if it is one that chooses.
pub(super) fn objects(part: Option<&'static CostPart>) -> Option<&'static Objects> {
    if let Some(CostPart::Choose(objects)) = part {
        Some(objects)
    } else {
        None
    }
}

/// Whether `player` has an object to choose for the spell in `itself`
/// (see [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a
/// cost without having the necessary resources to pay it fully."
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    objects: &Objects,
) -> bool {
    !candidates(s, t, player, itself, objects, s.words_as_spell(itself)).is_empty()
}

/// Shows every player each card among `chosen` that lies in `player`'s hand
/// (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card,
/// show that card to all players for a brief time." A permanent and a card in exile are seen
/// already.
pub(super) fn reveal_chosen<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    chosen: Bitboard<L::Slot>,
) {
    for slot in chosen.one_per_stack().sorted(|slot| slot) {
        if s.object(slot).zone() == Zone::Hand {
            s.reveal(sink, player, slot);
        }
    }
}
