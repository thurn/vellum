// Generated from the card store by `just card header`: notes go below the end marker.
//! Fix What's Broken {2}{W}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay X life.
//! Return each artifact and creature card with mana value X from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FixWhatsBroken
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            mana_value_is_x(),
        ]),
    )))])
    .card();
