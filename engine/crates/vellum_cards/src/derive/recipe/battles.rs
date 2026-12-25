//! Attacks on a battle by its controller, for a card that asks about them and for a battle that
//! loses its last defense counter.

use vellum_card::{CardDef, CounterKind, Types};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, Permanent};

use super::opening::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{names, props};

/// The source, a battle with one defense counter, beside a creature of its controller's that
/// may attack it, through combat: the attack's damage removes the last counter (see CR 120.3h).
pub(super) fn defeat(def: &'static CardDef, place: Place) -> Option<Opening> {
    let mut out = Opening::new(
        def,
        place,
        "attack the source with its last defense counter",
    );
    let setup = &mut out.start.setup.players[P0.index()];
    let mut permanents = setup.permanents.to_vec();
    let permanent = permanents.iter_mut().find(|p| p.card == def.name)?;
    *permanent = permanent.counters(CounterKind::Defense, 1);
    setup.permanents = Vec::leak(permanents);
    out.permanent(P0, props::VANILLA.card);
    out.stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
    out.stimuli.push(Stimulus::Keep);
    Some(out)
}

/// The source's controller attacks beside a battle of theirs that the opponent protects, through
/// combat. The branches choose whether each creature attacks the opponent or the battle, which has
/// more defense counters than the attack removes, so that no back face is cast.
pub(super) fn attack(def: &'static CardDef, place: Place) -> Opening {
    let mut out = Opening::new(def, place, "attack beside a battle of yours");
    let battle = names::INVASION_OF_ZENDIKAR;
    let setup = &mut out.start.setup.players[P0.index()];
    let battles = [Permanent::new(battle).counters(CounterKind::Defense, 20)];
    setup.permanents = Vec::leak([setup.permanents, &battles].concat());
    out.admit(def, battle);
    if !def.front().types.contains(Types::CREATURE) {
        out.permanent(P0, props::VANILLA.card);
    }
    out.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    out
}
