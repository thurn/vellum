// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinkmoth Urn {5}
//! Artifact
//!
//! At the beginning of each player's first main phase, if this artifact is untapped, that player
//! adds {C} for each artifact they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkmothUrn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::EachPlayer))
            .only_if(&Condition::Is(Objects::This, Filter::Not(&Filter::Tapped)))
            .effect(&add_mana_of_kind(
                that_player(),
                ManaColor::Colorless,
                Amount::Count(&cards_in(
                    Zone::Battlefield,
                    &Players::ThatPlayer,
                    Filter::Types(Types::ARTIFACT),
                )),
            )),
    ])
    .card();
