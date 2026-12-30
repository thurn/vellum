//! Exchanging the text boxes of two permanents.
//!
//! Implements: CR 612.5, CR 701.12h

use vellum_card::Objects;

use super::control::two_permanents;
use super::{bound, lasting, layers};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Continuous;
use crate::table::Capability;
use crate::zones::tokens::stack::split_permanent;

/// [`Effect::ExchangeRulesText`](vellum_card::Effect::ExchangeRulesText): "exchange the text boxes
/// of [first] and [second]" ([CR 612.5]): "This replaces all of the rules text of each object with
/// the rules text of the other object."
///
/// Both texts are read before either changes ([CR 701.12h]): "In such an exchange, the rules text
/// of each permanent becomes the previous rules text of the other." With one of the two gone or an
/// illegal target, neither changes (see CR 701.12a). Each half is an effect of its own, so it
/// goes on when the other permanent leaves. The outcome is the two permanents, if they were
/// exchanged.
///
/// [CR 612.5]: https://yawgatog.com/resources/magic-rules/#R6125
/// [CR 701.12h]: https://yawgatog.com/resources/magic-rules/#R70112h
pub(crate) fn exchange_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Objects,
    second: Objects,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let Some((a, b)) = two_permanents(run, first, second) else {
        return Ok(Outcome::NOTHING);
    };
    let duration = lasting(duration, run.resolution().entry.controller());
    let (game, resolution) = run.resolving();
    let holder = if duration.bound_to_source() {
        let Some(source) = bound::bound_source(game, resolution, duration) else {
            return Ok(Outcome::NOTHING);
        };
        Some(source)
    } else {
        None
    };
    // Of several identical tokens kept as one object, only one is exchanged.
    let a = split_permanent(game.state, game.sink, a)?;
    let b = split_permanent(game.state, game.sink, b)?;
    let of_a = game.state.rules_text(game.table, a.slot())?;
    let of_b = game.state.rules_text(game.table, b.slot())?;
    let card = resolution.entry.card();
    let mut exchanged = Bitboard::EMPTY;
    for (permanent, text) in [(a, of_b), (b, of_a)] {
        let effect = Continuous::RulesText(permanent, text);
        match holder {
            Some(holder) => (game.state).start_bound(holder, card, effect, duration)?,
            None => (game.state).start_effect(card, effect, duration)?,
        }
        exchanged.insert(permanent.slot());
    }
    layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    if game.table.can(Capability::Echo) {
        // Echo asks when the creature came under its controller's control, whatever its text was
        // then (see CR 702.30a).
        for permanent in [a, b] {
            if game.state.object(permanent.slot()).is_summoning_sick() {
                crate::keywords::echo::came_under_control(game.state, game.table, permanent)?;
            }
        }
    }
    Ok(Outcome::acted_on(game.state, exchanged))
}

/// Whether "exchange the text boxes of [first] and [second]" would do anything now: a player who
/// "may" exchange them is asked only then (see CR 608.2d).
pub(crate) fn can_exchange<L: Layout>(
    run: &Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> bool {
    two_permanents(run, first, second).is_some()
}
