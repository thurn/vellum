// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of Makindi
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Put a charge counter on this land.
//! {T}, Remove a charge counter from this land: Add two mana of any one color. Spend this mana only
//! to cast kicked spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KICKED_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::WasKicked,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::ThroneOfMakindi
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::mana(
            Cost::of(
                ManaCost::NONE,
                &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
            ),
            ManaSet::any_color(2),
        )
        .spent_only(&KICKED_SPELLS),
    ])
    .card();
