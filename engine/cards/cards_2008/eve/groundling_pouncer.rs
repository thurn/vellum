// Generated from the card store by `just card header`: notes go below the end marker.
//! Groundling Pouncer {1}{G/U}
//! Creature — Faerie, 2/1
//!
//! {G/U}: This creature gets +1/+3 and gains flying until end of turn. Activate only once each turn
//! and only if an opponent controls a creature with flying.
// End of the generated card header.
// Provisional (unread 752eab70b64b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GroundlingPouncer
    .abilities(&[Ability::activated(Cost::mana(mana("{G/U}")))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::InZone(Zone::Battlefield),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
