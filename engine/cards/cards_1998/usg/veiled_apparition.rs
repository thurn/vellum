// Generated from the card store by `just card header`: notes go below the end marker.
//! Veiled Apparition {1}{U}
//! Enchantment
//!
//! When an opponent casts a spell, if this permanent is an enchantment, it becomes a 3/3 Illusion
//! creature with flying and "At the beginning of your upkeep, sacrifice this creature unless you
//! pay {1}{U}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeiledApparition
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::grant(0),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Illusion),
                ],
                Duration::Indefinite,
            )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::mana(mana("{1}{U}")),
        )),
    ])
    .card();
