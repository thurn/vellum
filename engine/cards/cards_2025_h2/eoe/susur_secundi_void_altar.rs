// Generated from the card store by `just card header`: notes go below the end marker.
//! Susur Secundi, Void Altar
//! Land — Planet
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Planet. Station only as a sorcery.)
//! 12+ | {1}{B}, {T}, Pay 2 life, Sacrifice a creature: Draw cards equal to the sacrificed
//! creature's power. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SusurSecundiVoidAltar
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[
            CostPart::TAP,
            CostPart::Life(2),
            CostPart::sacrifice(creature()),
        ],
    ))
    .as_a_sorcery()
    .effect(&Effect::Draw {
        player: you(),
        count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
