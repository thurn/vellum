// Generated from the card store by `just card header`: notes go below the end marker.
//! Riftstone Portal
//! Land
//!
//! {T}: Add {C}.
//! As long as this card is in your graveyard, lands you control have "{T}: Add {G} or {W}."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREEN_OR_WHITE: ManaSet = ManaSet {
    colors: 0b01_0001,
    amount: 1,
};

pub static CARD: CardDef = Printed::RiftstonePortal
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[land(), yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .in_graveyard(),
    ])
    .grants(&[Ability::tap_for_mana(GREEN_OR_WHITE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PORTAL: &str = Card::RiftstonePortal;

    pub const SCENARIOS: &[Scenario] = &[
        // The Portal in the graveyard lets the Island make {W} for the sorcery that costs {W}.
        Scenario::new("Riftstone Portal in the graveyard lets an Island pay for a white spell")
            .battlefield(P0, &[Card::Island])
            .graveyard(P0, &[PORTAL])
            .hand(P0, &[Prop::Sorcery])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Sorcery),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
