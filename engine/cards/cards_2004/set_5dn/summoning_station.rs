// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoning Station {7}
//! Artifact
//!
//! {T}: Create a 2/2 colorless Pincher creature token.
//! Whenever an artifact is put into a graveyard from the battlefield, you may untap this artifact.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PINCHER: CardDef = unprinted_token(
    "Pincher Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Pincher]),
    Colors::NONE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::SummoningStation
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &PINCHER, 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card()
    .creating(&[&PINCHER]);
