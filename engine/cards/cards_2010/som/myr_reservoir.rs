// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Reservoir {3}
//! Artifact
//!
//! {T}: Add {C}{C}. Spend this mana only to cast Myr spells or activate abilities of Myr.
//! {3}, {T}: Return target Myr card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrReservoir
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Myr),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Subtype(Subtype::Myr)),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Myr), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
