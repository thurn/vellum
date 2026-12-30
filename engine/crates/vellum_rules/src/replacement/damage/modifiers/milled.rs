//! Who mills cards for damage that a static ability replaces, and how many for each damage:
//! players an ability names that prevents the damage ([`Rewrite::PreventAndMill`],
//! [`Rewrite::PreventAndMillTimes`]), or the player who would be dealt it
//! ([`Rewrite::InsteadDamagedPlayerMills`]), with as many counters for the permanent that would deal
//! it ([`Rewrite::CountersOnThisAndDamagedPlayerMills`]). The controller may exile that many cards from the top
//! of their library instead ([`Rewrite::PreventAndExileTop`]), or that many of their choice from
//! their graveyard ([`Rewrite::PreventAndExileFromGraveyard`]), and may lose the game where it holds
//! fewer ([`Rewrite::ExileGraveyardOrLose`]).
//!
//! Implements: none. Reads the rewrites that its parent module gathers.

use super::super::{Candidate, Change, Damage, Taken};
use super::followed::gives_another;
use crate::PlayerSet;
use crate::card::Rewrite;
use crate::filter::is_for;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::State;

/// Cards milled for damage that the ability prevents.
const MILL: Taken = Taken::Mill { instead: false };

/// What `rewrite`, of an ability of the permanent in `slot`, does to the damage `p`, where it has
/// players mill cards for it. Damage that is not `preventable` is dealt, and the players of a
/// prevention effect mill all the same (see CR 615.12). "Instead that player mills that many
/// cards" prevents nothing: it replaces such damage too (see CR 614.1a).
pub(super) fn change<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    p: &Damage<L>,
    preventable: bool,
    rewrite: Rewrite,
) -> Option<Change> {
    let you = s.controller(slot);
    let named = |players| s.players().filter(|player| is_for(&players, player, you));
    let (mills, replaces, cards) = match (rewrite, p.to) {
        (Rewrite::PreventAndMill(players), _) => ((named(players), 1), preventable, MILL),
        (Rewrite::PreventAndMillTimes { players, times }, _) => {
            ((named(players), times), preventable, MILL)
        }
        (Rewrite::PreventAndExileTop, _) => (
            (PlayerSet::only(you), 1),
            preventable,
            Taken::ExileTop { instead: false },
        ),
        // Its caller finds it only for damage that can be prevented: a card is exiled "for each 1
        // damage prevented this way".
        (Rewrite::PreventAndExileFromGraveyard, _) => (
            (PlayerSet::only(you), 1),
            preventable,
            Taken::ExileFromGraveyard,
        ),
        // It replaces the damage and prevents nothing, so it applies to all damage (see CR 614.1a).
        (Rewrite::ExileGraveyardOrLose, _) => (
            (PlayerSet::only(you), 1),
            true,
            Taken::ExileFromGraveyardOrLose,
        ),
        (Rewrite::InsteadDamagedPlayerMills, Recipient::Player(player)) => (
            (PlayerSet::only(player), 1),
            true,
            Taken::Mill { instead: true },
        ),
        (Rewrite::InsteadDamagedPlayerExiles, Recipient::Player(player)) => (
            (PlayerSet::only(player), 1),
            true,
            Taken::ExileTop { instead: true },
        ),
        (Rewrite::CountersOnThisAndDamagedPlayerMills(kind), Recipient::Player(player)) => (
            (PlayerSet::only(player), 1),
            true,
            Taken::MillForCounters(kind),
        ),
        _ => return None,
    };
    Some(Change::PreventForMill {
        mills,
        prevents: replaces,
        cards,
    })
}

/// The first effect of `found` that has players mill for the damage, or gives another player tokens
/// or life for it ([`super::followed::gives_another`]), and the first that has others
/// mill, or another number of cards, where the order of the two matters: one of them takes the
/// damage away from the other. Two that leave the damage meet it in either order alike.
pub(super) fn offered<S: Copy>(
    found: &(impl Iterator<Item = Candidate<S>> + Clone),
    affected: Seat,
) -> [Option<Candidate<S>>; 2] {
    let takes_away = |change| {
        matches!(change, Change::PreventForMill { prevents: true, .. })
            || gives_another(change, affected)
    };
    let mut mills = (found.clone()).filter(|c| {
        matches!(c.change, Change::PreventForMill { .. }) || gives_another(c.change, affected)
    });
    let first = mills.next();
    let other = first.and_then(|first| {
        mills.find(|c| {
            c.change != first.change && (takes_away(c.change) || takes_away(first.change))
        })
    });
    [first, other]
}
