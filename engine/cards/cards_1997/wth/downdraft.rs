// Generated from the card store by `just card header`: notes go below the end marker.
//! Downdraft {2}{G}
//! Enchantment
//!
//! {G}: Target creature loses flying until end of turn.
//! Sacrifice this enchantment: It deals 2 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread c5e2421587e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Downdraft
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
