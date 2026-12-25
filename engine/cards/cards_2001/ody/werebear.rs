// Generated from the card store by `just card header`: notes go below the end marker.
//! Werebear {1}{G}
//! Creature — Human Bear Druid, 1/1
//!
//! {T}: Add {G}.
//! Threshold — This creature gets +3/+3 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 780b1ea622ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Werebear
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
