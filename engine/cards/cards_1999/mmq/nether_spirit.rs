// Generated from the card store by `just card header`: notes go below the end marker.
//! Nether Spirit {1}{B}{B}
//! Creature — Spirit, 2/2
//!
//! At the beginning of your upkeep, if this card is the only creature card in your graveyard, you
//! may return this card to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
);
const ONLY_CREATURE_CARD: Condition = Condition::All(&[
    Condition::Is(Objects::This, Filter::InZone(Zone::Graveyard)),
    Condition::Compare(
        Amount::Count(&CREATURE_CARDS),
        Comparison::Equal,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::NetherSpirit
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&ONLY_CREATURE_CARD)
            .effect(&may(you(), &return_to_battlefield(this()))),
    ])
    .card();
