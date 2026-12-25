// Generated from the card store by `just card header`: notes go below the end marker.
//! Untaidake, the Cloud Keeper
//! Legendary Land
//!
//! Untaidake enters tapped.
//! {T}, Pay 2 life: Add {C}{C}. Spend this mana only to cast legendary spells.
// End of the generated card header.
// Provisional (unread 0eca532292ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntaidakeTheCloudKeeper
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)]),
            ManaSet::of(ManaColor::Colorless, 2),
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Supertypes(Supertypes::LEGENDARY),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
