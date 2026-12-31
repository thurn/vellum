// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of Evil {2}{B}
//! Instant
//!
//! For each artifact or creature card in target opponent's graveyard, add {C} and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEY: Players = target_player();
static DEAD: Objects = cards_in(
    Zone::Graveyard,
    &THEY,
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
);

pub static CARD: CardDef = Printed::SpoilsOfEvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            add_mana_of_kind(you(), ManaColor::Colorless, Amount::Count(&DEAD)),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&DEAD),
            },
        ]))])
    .card();
