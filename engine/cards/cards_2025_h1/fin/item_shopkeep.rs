// Generated from the card store by `just card header`: notes go below the end marker.
//! Item Shopkeep {1}{R}
//! Creature — Human Citizen, 2/2
//!
//! Whenever you attack, target attacking equipped creature gains menace until end of turn. (It
//! can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKING_EQUIPPED: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
    Filter::Equipped,
]));

pub static CARD: CardDef = Printed::ItemShopkeep
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&ATTACKING_EQUIPPED)
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))])
    .card();
