// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire of Industry
//! Land
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add one mana of any color. Activate only if you control an artifact.
// End of the generated card header.
// Provisional (unread 920d5c267beb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpireOfIndustry
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::any_color(1),
        )
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
