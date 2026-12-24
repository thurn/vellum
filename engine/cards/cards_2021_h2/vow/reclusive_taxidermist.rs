// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclusive Taxidermist {1}{G}
//! Creature — Human Druid, 1/2
//!
//! This creature gets +3/+2 as long as there are four or more creature cards in your graveyard.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 50e0d5e68529, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReclusiveTaxidermist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(3, 2)],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
