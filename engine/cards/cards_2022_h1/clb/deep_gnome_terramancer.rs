// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Gnome Terramancer {1}{W}
//! Creature — Gnome Wizard, 2/2
//!
//! Flash
//! Mold Earth — Whenever one or more lands enter under an opponent's control without being played,
//! you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
//! Do this only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "Whenever one or more lands enter under an opponent's control without being played": once for
/// all the lands of one event, whichever opponents control them.
const LANDS_PUT_THERE: Trigger = Trigger::of(
    TriggerEvent::EntersUnplayed,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::EachOpponent),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::DeepGnomeTerramancer
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&LANDS_PUT_THERE)
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Plains),
                Found::OntoBattlefieldTapped,
            ),
        ))
        .do_only_once_each_turn()])
    .flavor_words(&[FlavorWord::new(0, "Mold Earth")])
    .card();
