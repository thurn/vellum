// Generated from the card store by `just card header`: notes go below the end marker.
//! Cynical Loner {1}{B}
//! Creature — Human Survivor, 3/1
//!
//! This creature can't be blocked by Glimmers.
//! Survival — At the beginning of your second main phase, if this creature is tapped, you may
//! search your library for a card, put it into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CynicalLoner
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Glimmer)),
        )),
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&may(
                you(),
                &search(you(), Filter::Any, Found::IntoGraveyard),
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Survival")])
    .card();
