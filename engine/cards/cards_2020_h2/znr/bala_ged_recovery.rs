// Generated from the card store by `just card header`: notes go below the end marker.
//! Bala Ged Recovery {2}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
//!
//! Bala Ged Sanctuary
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BalaGedRecovery,
    PrintedShape::BalaGedRecovery,
    &[
        Printed::BalaGedRecovery.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))]),
        Printed::BalaGedSanctuary.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RECOVERY: &str = Card::BalaGedRecovery;

    pub const SCENARIOS: &[Scenario] = &[
        // The land face goes away once a land has been played, and the spell stays.
        Scenario::new("Bala Ged Recovery can only be cast after a land play")
            .hand(P0, &[RECOVERY, Card::Forest])
            .battlefield(P0, &[Card::Forest; 3])
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .library(P0, &[Card::Forest])
            .library(P1, &[Card::Forest])
            .actions(&[
                // Pass, the Forest and the two faces.
                ME.deciding(DecisionKind::Priority, 4),
                ME.plays(Card::Forest),
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(RECOVERY),
                ME.targets(Prop::Flier),
                Resolve,
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has(Zone::Graveyard, RECOVERY, 1),
            ]),
        Scenario::new("Bala Ged Sanctuary is played tapped in place of the spell")
            .hand(P0, &[RECOVERY, Card::Forest])
            .battlefield(P0, &[Card::Forest; 3])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[Card::Forest])
            .library(P1, &[Card::Forest])
            .actions(&[
                ME.plays(RECOVERY),
                ME.tapped("Bala Ged Sanctuary", 1),
                ME.tapped(Card::Forest, 0),
                // The turn's land play is spent, so the Forest stays in hand.
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
