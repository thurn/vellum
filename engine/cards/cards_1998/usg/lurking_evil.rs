// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Evil {B}{B}{B}
//! Enchantment
//!
//! Pay half your life, rounded up: This enchantment becomes a 4/4 Phyrexian Horror creature with
//! flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Half the controller's life, rounded up.
const HALF_LIFE: CostPart = CostPart::LifeFor(&Amount::Half {
    of: &Amount::Life(Players::You),
    round_up: true,
});

pub static CARD: CardDef = Printed::LurkingEvil
    .abilities(&[Ability::activated(Cost::part(&HALF_LIFE)).effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Phyrexian),
            Modification::AddSubtype(Subtype::Horror),
        ],
        Duration::Indefinite,
    ))])
    .card();
