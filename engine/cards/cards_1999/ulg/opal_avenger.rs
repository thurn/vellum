// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Avenger {2}{W}
//! Enchantment
//!
//! When you have 10 or less life, if this permanent is an enchantment, it becomes a 3/5 Soldier
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You have 10 or less life".
const TEN_OR_LESS: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtMost,
    Amount::Fixed(10),
);

pub static CARD: CardDef = Printed::OpalAvenger
    .abilities(&[Ability::triggered(&Trigger::state(&TEN_OR_LESS))
        .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Soldier),
            ],
            Duration::Indefinite,
        ))])
    .card();
