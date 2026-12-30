//! Openings for "whenever a creature entering under an opponent's control causes a triggered
//! ability of that creature to trigger".

use vellum_card::{CardDef, Seat};
use vellum_scenario::{P0, P1};

use super::add_mana_for;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::Opening;
use crate::{names, props};

/// Each player casts a creature whose own ability its entering triggers, one with a target and one
/// without. The near misses are a noncreature permanent with such an ability, and a creature whose
/// entering triggers only another permanent's ability.
pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let mut cast = |title, player: Seat, card, beside: Option<&'static str>| {
        let mut opening = Opening::new(def, place, title);
        if let Some(beside) = beside {
            opening.permanent(player, beside);
            opening.admit(def, beside);
        }
        opening.own_turn(player);
        add_mana_for(&mut opening, player, card, 1);
        opening.cast(def, player, card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    };
    cast(
        "an opponent casts a creature whose ability its entering triggers",
        P1,
        names::ELVISH_VISIONARY,
        None,
    );
    cast(
        "an opponent casts a creature whose ability targets as it enters",
        P1,
        names::FLAMETONGUE_KAVU,
        None,
    );
    cast(
        "you cast a creature whose ability its entering triggers",
        P0,
        names::ELVISH_VISIONARY,
        None,
    );
    cast(
        "an opponent casts an artifact whose ability its entering triggers",
        P1,
        names::ICHOR_WELLSPRING,
        None,
    );
    cast(
        "an opponent casts a creature that another permanent sees enter",
        P1,
        props::GREEN_CREATURE.card,
        Some(names::SOUL_WARDEN),
    );
}
