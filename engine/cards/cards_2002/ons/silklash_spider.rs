// Generated from the card store by `just card header`: notes go below the end marker.
//! Silklash Spider {3}{G}{G}
//! Creature — Spider, 2/7
//!
//! Reach
//! {X}{G}{G}: This creature deals X damage to each creature with flying.
// End of the generated card header.
// Provisional (unread c54c583622be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilklashSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{G}{G}"))).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::X,
        }),
    ])
    .card();
