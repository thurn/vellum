// Generated from the card store by `just card header`: notes go below the end marker.
//! Spock, Voice of Reason {2}{U}
//! Legendary Creature — Vulcan Human Scientist, 3/2
//!
//! {2}, {T}: Draw a card for each nontoken permanent you control that entered this turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKENS_ENTERED: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Token),
    yours(),
    Filter::EnteredThisTurn,
]));

pub static CARD: CardDef = Printed::SpockVoiceOfReason
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&NONTOKENS_ENTERED),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Spock draws for a permanent that entered this turn")
                .hand(P0, &[Prop::ColorlessCreature])
                .battlefield(P0, &[Card::SpockVoiceOfReason, Card::Island, Card::Island])
                .library(P0, &[Card::Forest, Card::Island])
                .actions(&[
                    ME.casts(Prop::ColorlessCreature),
                    Resolve,
                    ME.activates(Card::SpockVoiceOfReason, 0),
                    Resolve,
                    ME.has(Zone::Hand, Card::Forest, 1),
                ]),
        ];
}
