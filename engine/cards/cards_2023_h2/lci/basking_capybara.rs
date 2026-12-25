// Generated from the card store by `just card header`: notes go below the end marker.
//! Basking Capybara {1}{G}
//! Creature — Capybara, 1/3
//!
//! Descend 4 — This creature gets +3/+0 as long as there are four or more permanent cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread b856d1e6ee3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaskingCapybara
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
