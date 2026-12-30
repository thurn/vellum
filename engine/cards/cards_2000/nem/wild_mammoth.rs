// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Mammoth {2}{G}
//! Creature — Elephant, 3/4
//!
//! At the beginning of your upkeep, if a player controls more creatures than each other player, the
//! player who controls the most creatures gains control of this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;


const CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));
const LEADS: Condition = Condition::Compare(
    CREATURES,
    Comparison::AtLeast,
    Amount::Plus(
        1,
        &Amount::Most(Players::EachOther(&Players::You), &CREATURES),
    ),
);
const LEADER: Players = Players::Who(&Players::EachPlayer, &LEADS);

pub static CARD: CardDef = Printed::WildMammoth
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::PlayersWho(Players::EachPlayer, &LEADS),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&LEADER)],
                Duration::Indefinite,
            )),
    ])
    .card();
