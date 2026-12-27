// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Dragon {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, destroy all Walls your opponents control.
//! Whenever this creature attacks, if defending player controls no Walls, it deals 2 damage to each
//! creature without flying that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Wall),
            Filter::Whose(&Players::EachOpponent),
        ])))),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents_controlled_by(
                    &Players::DefendingPlayer,
                    Filter::Subtype(Subtype::Wall),
                )),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
                amount: Amount::Fixed(2),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
