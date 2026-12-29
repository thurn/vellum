//! Pays "Exile the top creature card of your graveyard" ([`CostPart::ExileTopOfGraveyard`]) and
//! finds the cards that pay it. Nobody chooses them: a graveyard keeps its order (see
//! [CR 404.2]): "Each graveyard is kept in a single face-up pile. A player can examine the cards in
//! any graveyard at any time but normally can't change their order." The cards nearest the top that
//! the part accepts are the ones it takes, whatever lies between them.
//!
//! Implements: none. Pays such a part as the parent module's payment order says.
//!
//! [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042

use vellum_card::{CostAction, CostPart, Measure, Words};

use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// The cards of `player`'s graveyard that would pay `part` now, or none if there are too few (see
/// [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it fully."
/// `spell` is the card being cast, which has left the graveyard by the time its cost is paid, and
/// `words` what a text change makes of the words of the cost.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(in crate::casting) fn cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: Option<L::Slot>,
    part: &CostPart,
    words: &Words,
) -> Option<Bitboard<L::Slot>> {
    let CostPart::ExileTopOfGraveyard { count, filter } = part else {
        unreachable!("a part that takes the top cards of a graveyard");
    };
    let cards: Bitboard<L::Slot> = (s.graveyard(player).iter().rev().copied())
        .filter(|&slot| {
            Some(slot) != spell
                && s.card_behind(slot).is_some()
                && filter.matches(s, t, slot, player, words)
        })
        .take(usize::from(*count))
        .collect();
    (cards.count() == u32::from(*count)).then_some(cards)
}

/// Exiles `cards`, which [`cards`] found for `part`, from `player`'s graveyard, all at once.
#[cold]
#[inline(never)]
pub(in crate::casting) fn exile<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    part: &CostPart,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let chosen = part.top_of_graveyard().expect("such a part");
    debug_assert!(matches!(chosen.measure, Measure::Count(_)));
    super::pay_with_all(s, t, sink, CostAction::Exile, &chosen, player, cards)
}

/// Pays `part` for the spell or ability on top of the stack.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    part: &CostPart,
) -> Result<(), Full> {
    let entry = super::top(s);
    let (player, words) = (entry.controller(), s.entry_words(entry));
    let found = cards(s, t, player, None, part, &words);
    debug_assert!(found.is_some(), "the cost was payable as it was offered");
    exile(s, t, sink, player, part, found.unwrap_or(Bitboard::EMPTY))
}
