// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Tombstones {1}{B}
//! Creature — Wall, 0/1
//!
//! Defender (This creature can't attack.)
//! At the beginning of your upkeep, this creature's base toughness becomes equal to 1 plus the
//! number of creature cards in your graveyard. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOUGHNESS: Amount = Amount::Plus(
    1,
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::CREATURE),
    )),
);

pub static CARD: CardDef = Printed::WallOfTombstones
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&modify(
            this(),
            &[Modification::SetBaseToughness(&TOUGHNESS)],
            Duration::Indefinite,
        )),
    ])
    .card();
