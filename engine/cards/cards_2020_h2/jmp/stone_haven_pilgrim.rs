// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Haven Pilgrim {1}{W}
//! Creature — Kor Cleric, 2/2
//!
//! Whenever this creature attacks, if you control an artifact or enchantment, this creature gets
//! +1/+1 and gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 1eec89d0c05f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneHavenPilgrim
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
