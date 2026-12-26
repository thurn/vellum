//! Effects of a resolving spell or ability that change who controls a permanent: one player
//! gains control of it, or two players exchange control of two.
//!
//! Implements: CR 701.12a, CR 701.12b

use vellum_card::{Modification, Objects};
use vellum_kernel::reference::{Permanent, Permanents};

use super::{bound, control_changes, layers, start};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Event;
use crate::resolution::Resolution;
use crate::state::{Continuous, Duration, LayerChange};
use crate::table::Capability;

/// The controller of what is resolving gains control of a permanent
/// (see [CR 613.1b](https://yawgatog.com/resources/magic-rules/#R6131b)): a layer-2 effect.
/// It has not been under its new controller's control since their most recent turn began
/// (see [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)). Nothing changes for a
/// controller who has left the game (see [CR 800.4b]): "If an object would change to the
/// control of a player who has left the game, it doesn't."
///
/// [CR 800.4b]: https://yawgatog.com/resources/magic-rules/#R8004b
pub fn gain_control<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    permanent: Permanent<L>,
    duration: Duration,
) -> Result<(), Full> {
    give_control(
        game,
        resolution,
        permanent,
        resolution.entry.controller(),
        (duration, None),
    )
}

/// [`gain_control`] for `player`, whom the effect names: "target opponent gains control of
/// target permanent you control" ([`Modification::ControlBy`], see [CR 613.1b]): "Layer 2:
/// Control-changing effects are applied."
///
/// It lasts for `duration`, held by the attachment beside it if one keeps it going
/// ([`Duration::WhileHolderAttached`]).
///
/// [CR 613.1b]: https://yawgatog.com/resources/magic-rules/#R6131b
fn give_control<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    permanent: Permanent<L>,
    player: Seat,
    (duration, holder): (Duration, Option<Permanent<L>>),
) -> Result<(), Full> {
    let object = permanent.into();
    if game.state.has_departures() && !game.state.players().contains(player) {
        return Ok(());
    }
    // Taking the permanent before this one may have left the layer results out of date.
    layers::refresh(game.state, game.table, game.sink)?;
    let kept = game.state.controller(permanent.slot()) == player;
    let control = Continuous::Layer(permanent, LayerChange::Control(player));
    if let Some(holder) = holder {
        bound::start_held(game, resolution, holder, control, duration)?;
    } else {
        start(game, resolution, control, duration)?;
    }
    // A player who controlled it already has not come to control it now, so it stays as ready to
    // attack as it was (see CR 302.6): "unless the creature has been under its controller's
    // control continuously since their most recent turn began."
    if kept {
        return Ok(());
    }
    game.state.set_summoning_sick(permanent, true);
    // See CR 702.30a: a permanent with echo now owes its echo cost to its new controller.
    if game.table.can(Capability::Echo) {
        crate::keywords::echo::came_under_control(game.state, game.table, permanent)?;
    }
    game.settle(Event::GainControl { object, player })
}

/// "Gain control of [permanents]" ([`Modification::Control`]) and "[player] gains control of
/// [permanents]" ([`Modification::ControlBy`]), for each part of a resolving effect that says
/// so. False when one names no player, as a target that has become illegal does, so the effect
/// does nothing.
pub(super) fn change_control<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
    modifications: &[Modification],
    lasting: (Duration, Option<Permanent<L>>),
) -> Result<bool, Full> {
    for modification in modifications {
        let player = if let Modification::ControlBy(player) = modification {
            run.one(**player)
        } else if let Modification::Control = modification {
            Some(run.resolution().entry.controller())
        } else {
            continue;
        };
        let Some(player) = player else {
            return Ok(false);
        };
        let mut left = permanents;
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let (game, resolution) = run.resolving();
            give_control(game, resolution, permanent, player, lasting)?;
        }
        control_changes::changed(run.game())?;
    }
    Ok(true)
}

/// [`Effect::ExchangeControl`](vellum_card::Effect::ExchangeControl): "exchange control of
/// [first] and [second]". The outcome is the two permanents, if they were exchanged.
///
/// [CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a): "When such a spell or
/// ability resolves, if the entire exchange can't be completed, no part of the exchange
/// occurs." A side that names no permanent, as a target that has become illegal or has left
/// the battlefield names none, exchanges nothing.
///
/// [CR 701.12b](https://yawgatog.com/resources/magic-rules/#R70112b): "When control of two
/// permanents is exchanged, if those permanents are controlled by different players, each of
/// those players simultaneously gains control of the permanent that was controlled by the
/// other player. If, on the other hand, those permanents are controlled by the same player,
/// the exchange effect does nothing." The two changes of control are layer-2 effects that
/// begin together, with one timestamp, and last for the rest of the game
/// ([CR 611.2a](https://yawgatog.com/resources/magic-rules/#R6112a): "If no duration is
/// stated, it lasts until the end of the game."). Neither permanent has been under its new
/// controller's control since their most recent turn began
/// (see [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)).
pub(crate) fn exchange_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> Result<Outcome<L>, Full> {
    // One operand twice is "two target permanents": the two exchange with each other. With one
    // of them an illegal target, one is left and nothing happens (see CR 701.12a).
    let named = if first == second {
        let mut slots = run
            .permanents(first)
            .slots()
            .sorted(|slot| slot)
            .into_iter();
        match (slots.next(), slots.next(), slots.next()) {
            (Some(a), Some(b), None) => Some((a, b)),
            _ => None,
        }
    } else {
        let one = run.permanents(first).slots().sole();
        one.zip(run.permanents(second).slots().sole())
    };
    let Some((a, b)) = named else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let (Some(a), Some(b)) = (game.state.permanent_at(a), game.state.permanent_at(b)) else {
        unreachable!("the permanents an instruction names are on the battlefield");
    };
    let (a_controller, b_controller) = (
        game.state.controller(a.slot()),
        game.state.controller(b.slot()),
    );
    if a == b || a_controller == b_controller {
        return Ok(Outcome::NOTHING);
    }
    let exchange = [
        Continuous::Layer(a, LayerChange::Control(b_controller)),
        Continuous::Layer(b, LayerChange::Control(a_controller)),
    ];
    (game.state).start_effects(resolution.entry.card(), &exchange, Duration::Indefinite)?;
    layers::refresh(game.state, game.table, game.sink)?;
    for (permanent, player) in [(a, b_controller), (b, a_controller)] {
        let permanent =
            (game.state.permanent(permanent.into())).expect("a permanent changing control");
        game.state.set_summoning_sick(permanent, true);
        if game.table.can(Capability::Echo) {
            crate::keywords::echo::came_under_control(game.state, game.table, permanent)?;
        }
        let object = permanent.into();
        game.settle(Event::GainControl { object, player })?;
    }
    control_changes::changed(game)?;
    let mut exchanged = Bitboard::single(a.slot());
    exchanged.insert(b.slot());
    Ok(Outcome::acted_on(game.state, exchanged))
}
