// Generated from the card store by `just card header`: notes go below the end marker.
//! Veil of Birds {U}
//! Enchantment
//!
//! When an opponent casts a spell, if this permanent is an enchantment, it becomes a 1/1 Bird
//! creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeilOfBirds
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Bird),
                ],
                Duration::Indefinite,
            )),
    ])
    .card();
