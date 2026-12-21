// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisa's Bidding {2}{B}{B}
//! Sorcery
//!
//! Create two 2/2 black Zombie creature tokens.
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Gisa's Bidding
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::GisasBidding
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ZOMBIE, 2)),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIDDING: &str = Card::GisasBidding;
    const THIRST: &str = Card::ThirstForDiscovery;

    /// P0's library, top first: three nonland cards for Thirst for Discovery to draw, so that
    /// no basic land can be discarded to it.
    const DRAWS: &[&str] = &[Prop::Artifact, Prop::Artifact, Prop::Artifact, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gisa's Bidding cast from hand creates two Zombie tokens")
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[BIDDING])
            .actions(&[
                ME.casts(BIDDING),
                Resolve,
                ME.has(Zone::Graveyard, BIDDING, 1),
                ME.controls("Zombie Token", 2),
            ]),
        Scenario::new("Gisa's Bidding discarded is cast for its madness cost")
            .interaction(&[THIRST])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[THIRST, BIDDING])
            .library(P0, DRAWS)
            .actions(&[
                ME.casts(THIRST),
                Resolve,
                ME.picks(BIDDING),
                ME.yes(),
                Resolve,
                ME.has(Zone::Graveyard, BIDDING, 1),
                ME.has(Zone::Exile, BIDDING, 0),
                ME.controls("Zombie Token", 2),
            ]),
        Scenario::new("Gisa's Bidding discarded with no black mana goes to the graveyard")
            .interaction(&[THIRST])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[THIRST, BIDDING])
            .library(
                P0,
                &[Prop::Artifact, Prop::Instant, Prop::Vanilla, Card::Island],
            )
            .actions(&[
                ME.casts(THIRST),
                Resolve,
                ME.picks(BIDDING),
                ME.picks(Prop::Artifact),
                Resolve,
                ME.has(Zone::Graveyard, BIDDING, 1),
                ME.has(Zone::Exile, BIDDING, 0),
                ME.controls("Zombie Token", 0),
            ]),
    ];
}
