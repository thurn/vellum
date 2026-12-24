// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Blightcutter {2}{G}
//! Creature — Insect Druid, 2/2
//!
//! Protection from black
//! Threshold — This creature gets +1/+1 for each black permanent your opponents control as long as
//! there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 0d14b90bd722, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoBlightcutter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Colors(Colors::BLACK),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Colors(Colors::BLACK),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
