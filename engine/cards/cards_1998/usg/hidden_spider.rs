// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Spider {G}
//! Enchantment
//!
//! When an opponent casts a creature spell with flying, if this permanent is an enchantment, it
//! becomes a 3/5 Spider creature with reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::EachOpponent,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])
    },
);

pub static CARD: CardDef = Printed::HiddenSpider
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::REACH),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Spider),
            ],
            Duration::Indefinite,
        ))])
    .card();
