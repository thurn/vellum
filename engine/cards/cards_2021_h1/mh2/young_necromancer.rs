// Generated from the card store by `just card header`: notes go below the end marker.
//! Young Necromancer {4}{B}
//! Creature — Human Warlock, 2/3
//!
//! When this creature enters, you may exile two cards from your graveyard. When you do, return
//! target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_TWO: Effect = sequence(&[
    Effect::MayPay {
        player: you(),
        cost: Cost::part(&CostPart::exile(2, Zone::Graveyard, Filter::Any)),
    },
    reflexive(if_you_do(), 1),
]);

pub static CARD: CardDef = Printed::YoungNecromancer
    .abilities(&[
        when_enters(&EXILE_TWO),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
