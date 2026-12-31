//! Whether the instruction of an [`Effect::May`](vellum_card::Effect::May) would do nothing,
//! so that there is no question to ask.
//!
//! Implements: none. The resolution choice rule belongs to the choices module.

use vellum_card::{CounterKind, Objects, Players};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::{layers, rule_change};
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::RuleKind;

/// Whether `of` is a target with neither a current object nor saved copiable values.
/// A target that has moved since it was chosen is still copied,
/// as it last existed: "If the effect requires information from a specific object ... the effect
/// uses the current information of that object if it's in the public zone it was expected to be
/// in; if it's no longer in that zone ... the effect uses the object's last known information"
/// (see CR 608.2h).
pub(super) fn no_target_to_copy<L: Layout>(run: &mut Run<'_, '_, L>, of: Objects) -> bool {
    let scene = run.scene();
    matches!(of, Objects::Target(_))
        && scene.objects(of).is_empty()
        && !scene.moved(of).any(|known| known.copiable.is_some())
}

/// Whether none of `drawers` may draw a card now, as a player who "can't draw more than one
/// card each turn" and has drawn one may not (`rule_change::draws_allowed`). Then a "you may
/// draw" does nothing whichever way it is answered, so it is not asked.
pub(super) fn draws_nothing<L: Layout>(run: &mut Run<'_, '_, L>, drawers: Players) -> bool {
    let mut players = run.in_turn_order(drawers);
    let game = run.game();
    players.all(|who| {
        use vellum_kernel::Number as _;
        rule_change::draws_allowed(game.state, game.table, who, L::Count::ONE).is_zero()
    })
}

/// Whether `permanents` are some, and none of them can have a counter of `kind` put on it
/// (`rule_change::permanent_cant_get_counters`).
pub(super) fn all_barred<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Bitboard<L::Slot>,
    kind: CounterKind,
) -> bool {
    let game = run.game();
    let barred =
        |slot| rule_change::permanent_cant_get_counters(game.state, game.table, slot, kind);
    !permanents.is_empty() && permanents.all(barred)
}

/// Whether none of `getters` can get a counter of `kind` (`rule_change::cant_get_counters`).
pub(super) fn gets_nothing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    getters: Players,
    kind: CounterKind,
) -> Result<bool, Stop> {
    let mut players = run.in_turn_order(getters);
    let game = run.game();
    if game.table.rules_of(RuleKind::CantGetCounters).is_empty() {
        return Ok(false);
    }
    // An instruction before this one may have changed what the layers read.
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(players.all(|who| rule_change::cant_get_counters(game.state, game.table, who, kind)))
}

/// Whether something stops `searcher` from searching `owner`'s library as this resolves.
pub(super) fn cant_search<L: Layout>(
    run: &mut Run<'_, '_, L>,
    searcher: Seat,
    owner: Seat,
) -> Result<bool, Stop> {
    let you = run.you();
    Ok(rule_change::cant_search(run.game(), searcher, owner, you)?)
}
