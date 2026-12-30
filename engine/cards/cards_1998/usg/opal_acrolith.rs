// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Acrolith {2}{W}
//! Enchantment
//!
//! Whenever an opponent casts a creature spell, if this permanent is an enchantment, it becomes a
//! 2/4 Soldier creature.
//! {0}: This permanent becomes an enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalAcrolith
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Types(Types::CREATURE),
        ))
        .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(4)),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Soldier),
            ],
            Duration::Indefinite,
        )),
        Ability::activated(Cost::mana(mana("{0}"))).effect(&modify(
            this(),
            &[Modification::SetTypes(Types::ENCHANTMENT)],
            Duration::Indefinite,
        )),
    ])
    .card();
