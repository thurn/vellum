// Generated from the card store by `just card header`: notes go below the end marker.
//! Deputy of Detention {1}{W}{U}
//! Creature — Vedalken Wizard, 1/3
//!
//! When this creature enters, exile target nonland permanent an opponent controls and all other
//! nonland permanents that player controls with the same name as that permanent until this creature
//! leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const THAT_PLAYER: Players = controller_of(THAT);
const OTHERS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &THAT_PLAYER,
    filter: Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::SameNameAs(&THAT),
    ]),
};

pub static CARD: CardDef = Printed::DeputyOfDetention
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&exile_until_this_leaves(Objects::And(&THAT, &OTHERS)))])
    .card();
