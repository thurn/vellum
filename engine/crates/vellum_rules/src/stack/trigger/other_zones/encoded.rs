//! The triggered abilities that cards in exile give the creatures they are encoded on (cipher).
//!
//! Implements: none. Finds listeners for the matching that the `trigger` module declares.

use vellum_card::GrantIx;
use vellum_kernel::memos::LinkKind;

use super::super::{ability, fire_granted, of_permanent};
use crate::card::{FaceAbility, FaceIx};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{MatchedEvent, Recipient};
use crate::state::{State, TriggeredAbility};
use crate::table::GameTable;

/// Has the ability of cipher trigger once for each card encoded on the source of `e`, combat damage
/// dealt to a player (see [CR 702.99a]): "that creature has ‘Whenever this creature deals combat
/// damage to a player, you may copy the encoded card and you may cast the copy without paying its
/// mana cost.’" The permanent is the ability's source and its controller now controls it, whoever
/// cast the card. The card goes with the trigger as what granted the ability. A permanent that lost
/// its abilities has none of these, and the cards stay encoded on it.
///
/// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
#[cold]
#[inline(never)]
pub(super) fn fire<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    let &MatchedEvent::Damage {
        source,
        to: Recipient::Player(_),
        combat: true,
        ..
    } = e
    else {
        return Ok(());
    };
    let cards = s.linked(LinkKind::EncodedOn, source);
    if cards.is_empty() || s.permanent(source).is_none() || s.lost_beyond_mana(source.slot) {
        return Ok(());
    }
    let definition = t
        .cipher_card()
        .expect("a game with a card that has cipher has its ability");
    let granted = TriggeredAbility::of(FaceAbility::Grant(GrantIx::new(0)));
    let of = of_permanent(s, source.slot, definition, FaceIx::FRONT, granted);
    let trigger = (ability(t, &of).trigger()).expect("cipher grants a triggered ability");
    for &card in s.in_game_order(t, cards)?.iter() {
        let card = s.object_ref(card);
        fire_granted(s, t, trigger, of, e, None, Some(card))?;
    }
    Ok(())
}
