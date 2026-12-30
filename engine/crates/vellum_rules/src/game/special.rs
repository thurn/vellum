//! Special actions taken from the hand: plot, foretell, suspend and discarding. An effect may let a player
//! plot the top card of their library too ([`super::plot_top`]). And paying to ignore the effect of
//! a permanent, which any player may do ([`super::ignoring`]).
//!
//! Each is an activated ability of its card ([`vellum_card::OfKind::SpecialAction`]). Those of a
//! card in a hand are offered by the scan that offers cycling at priority, with their timing. Its cost is paid by the machine that pays for activations, with
//! the ability on the stack meanwhile; once the cost is paid, its effect happens at once and
//! the ability never resolves, and the player who took it keeps priority.
//!
//! Implements: CR 116.2d, CR 116.2e, CR 116.2h, CR 116.2k

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Sink};
use crate::state::{AbilityRef, RuleKind, StackEntry, StackItem, State, Zone};
use crate::table::GameTable;
use vellum_card::Span;
use vellum_kernel::trackers::Count;

/// Whether `entry`, on the stack while its cost is paid, is a special action, which doesn't
/// use the stack (see [CR 116.1]): "Special actions are actions a player may take when they
/// have priority that don't use the stack."
///
/// [CR 116.1]: https://yawgatog.com/resources/magic-rules/#R1161
#[inline]
pub(crate) fn is_special_action<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> bool {
    // A special action's card stays in its owner's hand, or on top of their library, until its
    // effect exiles or discards it: most activations are of permanents, which the zone tells apart before the
    // ability is read. A special action of a permanent is one only in a game with a card that has an
    // effect to ignore, and stays one if its permanent leaves as its cost is paid.
    matches!(
        entry.item,
        StackItem::Activated { of: AbilityRef { source: Some(source), .. }, .. }
            if matches!(s.object(source.slot).zone(), Zone::Hand | Zone::Library)
                || !t.rules_of(RuleKind::Ignored).is_empty()
    ) && entry
        .ability_in(t)
        .is_some_and(vellum_card::Ability::is_special_action)
}

/// Takes the special action whose cost `player` has just paid: its effect happens now, and
/// `player` receives priority again.
///
/// Foretelling is one ([CR 116.2h]): "A player who has a card with foretell in their hand may
/// pay {2} and exile that card face down. This is a special action. A player may take this
/// action any time they have priority during their turn." So is plotting ([CR 116.2k]): "A
/// player who has a card with plot in their hand may exile that card. This is a special
/// action. A player can take this action any time they have priority during their own turn
/// while the stack is empty." So is paying to ignore an effect ([CR 116.2d]): "Some effects from
/// static abilities allow a player to take an action to ignore the effect from that ability for a
/// duration. Doing so is a special action. A player can take such an action any time they have
/// priority." So is discarding a card that says its owner may ([CR 116.2e]): "Doing so is a special
/// action. A player can take such an action any time they have priority." Then the player gets
/// priority back (see [CR 116.3]): "If a
/// player takes a special action, that player receives priority afterward."
///
/// [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
/// [CR 116.2e]: https://yawgatog.com/resources/magic-rules/#R1162e
/// [CR 116.2h]: https://yawgatog.com/resources/magic-rules/#R1162h
/// [CR 116.2k]: https://yawgatog.com/resources/magic-rules/#R1162k
/// [CR 116.3]: https://yawgatog.com/resources/magic-rules/#R1163
#[cold]
#[inline(never)]
pub(crate) fn take<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    let counts = t
        .tally_place(Count::CardsForetold, Span::ThisTurn)
        .is_some();
    let foretells = (counts || t.listens_anywhere().hears(EventKind::Acted))
        && (s.stack().last())
            .and_then(|entry| entry.ability_in(t))
            .is_some_and(vellum_card::Ability::is_foretell);
    crate::stack::resolve::immediate::carry_out_top(s, t, sink)?;
    // See CR 702.143c: "If an effect refers to foretelling a card, it means performing the special
    // action associated with a foretell ability."
    if foretells {
        if counts {
            s.count(t, Count::CardsForetold, player)?;
            // A static ability may read a count of the turn.
            crate::continuous::layers::rederive(s, t)?;
        }
        crate::stack::trigger::player_acted(s, t, player, vellum_card::Act::Foretells)?;
    }
    s.give_priority(player);
    Ok(())
}
