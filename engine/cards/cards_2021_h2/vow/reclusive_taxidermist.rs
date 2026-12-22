// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclusive Taxidermist {1}{G}
//! Creature — Human Druid, 1/2
//!
//! This creature gets +3/+2 as long as there are four or more creature cards in your graveyard.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 50e0d5e68529: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
