// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to the Netherworld {B}
//! Sorcery
//!
//! Return target black creature card from your graveyard to your hand.
//! Madness {0} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 5f642d9cfd7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToTheNetherworld
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Colors(Colors::BLACK),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(ManaCost::NONE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALL: &str = Card::CallToTheNetherworld;
    const CORPSE: &str = Card::WalkingCorpse;
    const THRILL: &str = Card::ThrillOfPossibility;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Call to the Netherworld discarded is cast for its madness cost")
        .interaction(&[CORPSE, THRILL])
        .hand(P0, &[THRILL, CALL])
        .battlefield(P0, &[Card::Mountain, Card::Mountain])
        .graveyard(P0, &[CORPSE])
        .library(P0, &[Card::Forest, Card::Island])
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.targets(CORPSE),
            Resolve,
            ME.has(Zone::Hand, CORPSE, 1),
            ME.has(Zone::Graveyard, CALL, 1),
        ])];
}
