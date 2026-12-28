// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtbound Primoc {2}{R}
//! Creature — Bird Beast, 2/3
//!
//! Flying
//! At the beginning of your upkeep, if a player controls more Wizards than each other player, the
//! player who controls the most Wizards gains control of this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WIZARDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Wizard),
    Filter::Whose(&Players::You),
])));
/// This player controls more Wizards than each other player.
const LEADS: Condition = Condition::Compare(
    WIZARDS,
    Comparison::AtLeast,
    Amount::Plus(
        1,
        &Amount::Most(Players::EachOther(&Players::You), &WIZARDS),
    ),
);
const LEADER: Players = Players::Who(&Players::EachPlayer, &LEADS);

pub static CARD: CardDef = Printed::ThoughtboundPrimoc
    .keywords(Keywords::FLYING)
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
