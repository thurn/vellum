//! Openings that play spells at the other player: crimes, and a spell copied; and spells whose
//! resolution is an act of their caster: a scry, a surveil, a search of their library.

use vellum_card::{Act, CardDef, Castings, FaceIx, Seat};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Pick};

use super::opening::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::{names, props};

/// Aims the spell `player` is casting at the other player: the first seat of the scenario's
/// setup, in seat order, that is not `player`.
fn at_other(out: &mut Opening, player: Seat) {
    let other = (0..out.start.setup.players.len())
        .filter_map(|i| Seat::try_new(i as u8))
        .find(|&seat| seat != player)
        .expect("a scenario with a spell aimed at an opponent has one");
    out.stimuli.push(Stimulus::Aim(Action::answer(
        player,
        DecisionKind::Target,
        Pick::Player { player: other },
    )));
}

/// `player` commits two crimes in one turn: Lightning Bolt at the other player, twice. The
/// second shows an ability that triggers only once each turn apart from one that triggers on
/// each crime.
pub(super) fn crimes(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut out = Opening::new(def, place, "commit two crimes");
    out.own_turn(player);
    out.permanent(player, names::MOUNTAIN);
    out.permanent(player, names::MOUNTAIN);
    for _ in 0..2 {
        out.cast(def, player, names::LIGHTNING_BOLT);
        at_other(&mut out, player);
    }
    // The second Bolt is a second card in the hand.
    let setup = &mut out.start.setup.players[player.index()];
    setup.hand = Vec::leak([setup.hand, &[names::LIGHTNING_BOLT]].concat());
    out
}

/// `player` casts Enraged Huorn, whose ability makes the Ring tempt them as it enters.
pub(super) fn ring_tempts(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut out = Opening::new(def, place, "the Ring tempts a player");
    out.own_turn(player);
    for _ in 0..5 {
        out.permanent(player, names::FOREST);
    }
    out.cast(def, player, names::ENRAGED_HUORN);
    out
}

/// `player` casts Lightning Bolt at the other player and copies it with Fork: a spell cast,
/// then a spell cast and a copy put on the stack.
pub(super) fn copy_spell(def: &'static CardDef, place: Place, player: Seat) -> Opening {
    let mut out = Opening::new(def, place, "cast a spell and copy it");
    out.own_turn(player);
    for _ in 0..3 {
        out.permanent(player, names::MOUNTAIN);
    }
    out.cast(def, player, names::LIGHTNING_BOLT);
    at_other(&mut out, player);
    // Fork answers with Lightning Bolt still on the stack.
    out.cast(def, player, names::FORK);
    out.stimuli.pop();
    out.stimuli.push(Stimulus::TryRespond(
        player,
        Action::cast(player, names::FORK),
    ));
    out.aim(player, names::LIGHTNING_BOLT);
    out
}

/// `caster` casts a spell that targets the source, `source` by name. The opponent casts removal,
/// which targets only what an opponent controls. The source's controller casts a sorcery that
/// targets any creature.
pub(super) fn target_source(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    caster: Seat,
) -> Opening {
    let mut out = Opening::new(def, place, "target the source with removal");
    if place == Place::Hand {
        out.permanent(P0, props::VANILLA.card);
        let setup = &mut out.start.setup.players[P1.index()];
        setup.graveyard = Vec::leak([setup.graveyard, &[props::VANILLA.card]].concat());
        out.cast(def, P0, def.name);
    }
    out.own_turn(caster);
    let spell = if caster == P0 {
        props::SORCERY
    } else {
        props::REMOVAL
    };
    out.cast(def, caster, spell.card);
    out.aim(caster, source);
    out
}

/// Player 0 casts the card in hand for its casting option at index `option`, then targets it
/// with their own sorcery, which puts it into its owner's library: the card leaves the
/// battlefield without dying, and the cost counts as paid as it leaves.
pub(super) fn target_source_cast_for(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    option: u8,
) -> Opening {
    let mut out = Opening::new(def, place, format!("cast for option {option}, then remove"));
    out.stimuli.push(Stimulus::Try(Action::Cast {
        player: P0,
        card: def.name,
        face: FaceIx::FRONT,
        costs: Castings::only(option),
    }));
    out.cast(def, P0, props::SORCERY.card);
    out.aim(P0, source);
    out
}

/// `player` performs `act` with a spell of their own: Era of Enlightenment's first chapter
/// scries 2 as it enters, Consider surveils 1 and Demonic Tutor searches their library. `None`
/// for an act no spell performs.
pub(super) fn act(def: &'static CardDef, place: Place, player: Seat, act: Act) -> Option<Opening> {
    let (label, land, lands, spell) = match act {
        Act::Scry => ("scry", names::PLAINS, 2, names::ERA_OF_ENLIGHTENMENT),
        Act::Surveil => ("surveil", names::ISLAND, 1, names::CONSIDER),
        Act::SearchOwnLibrary => (
            "search their library",
            names::SWAMP,
            2,
            names::DEMONIC_TUTOR,
        ),
        Act::Crews
        | Act::Saddles
        | Act::BecomesCrewed
        | Act::BecomesSaddled
        | Act::DayNightChanges
        | Act::Expend => return None,
    };
    let mut out = Opening::new(def, place, label);
    out.own_turn(player);
    for _ in 0..lands {
        out.permanent(player, land);
    }
    out.cast(def, player, spell);
    Some(out)
}

/// `player` casts enough 2-mana Grizzly Bears to spend at least `n` mana on spells this turn.
pub(super) fn expend(def: &'static CardDef, place: Place, player: Seat, n: u8) -> Opening {
    let mut out = Opening::new(def, place, "expend mana on spells");
    out.own_turn(player);
    let count = usize::from(n).div_ceil(2).max(1);
    for _ in 0..count * 2 {
        out.permanent(player, names::FOREST);
    }
    for _ in 0..count {
        out.cast(def, player, names::GRIZZLY_BEARS);
    }
    if count > 1 {
        let setup = &mut out.start.setup.players[player.index()];
        let mut hand = setup.hand.to_vec();
        hand.extend(std::iter::repeat_n(names::GRIZZLY_BEARS, count - 1));
        setup.hand = Vec::leak(hand);
    }
    out
}

/// Even a spell that can target any creature may require a particular combat step.
/// Let the opponent declare attackers before trying a defensive spell.
pub(super) fn cast_during_combat(condition: &vellum_card::Condition) -> Option<super::Recipe> {
    use vellum_card::{Condition, TurnPhase, TurnPoint, TurnStep};
    let (attacker, step) = if condition.any(&|c| {
        matches!(
            c,
            Condition::BeenAttackedThisStep(_)
                | Condition::During {
                    point: TurnPoint::Step(TurnStep::DeclareAttackers),
                    ..
                }
        )
    }) {
        (P1, TurnStep::DeclareAttackers)
    } else if condition.any(&|c| {
        matches!(
            c,
            Condition::During {
                point: TurnPoint::Phase(TurnPhase::Combat)
                    | TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
                ..
            }
        )
    }) {
        (P0, TurnStep::BeginningOfCombat)
    } else {
        return None;
    };
    Some(super::Recipe::TargetAttacker {
        attacker,
        action: super::CombatAction::Cast,
        step,
        through_damage: false,
    })
}
