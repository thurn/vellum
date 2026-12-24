// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Summons {X}{B}{B}
//! Sorcery
//!
//! Each player mills X cards. For each creature card put into a graveyard this way, you create a
//! tapped 2/2 black Zombie creature token. (To mill a card, a player puts the top card of their
//! library into their graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::DreadSummons
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Mill {
            player: each_player(),
            count: Amount::X,
        },
        Effect::CreateTokens {
            player: Players::You,
            token: &ZOMBIE,
            count: Amount::Count(&Objects::Matching(
                &Objects::Those,
                // With Rest in Peace out, the milled cards are exiled and count for nothing.
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Graveyard),
                ]),
            )),
            arrival: Arrival::TAPPED,
        },
    ]))])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dread Summons counts no creature card that Rest in Peace exiles")
                .interaction(&[Card::RestInPeace, Card::Six])
                .battlefield(P0, &[Card::Swamp; 3])
                .battlefield(P1, &[Card::RestInPeace])
                .hand(P0, &[Card::DreadSummons])
                .library(P0, &[Card::Six])
                .library(P1, &[Card::Six])
                .actions(&[
                    ME.casts(Card::DreadSummons),
                    ME.x(1),
                    Resolve,
                    ME.has(Zone::Exile, Card::Six, 1),
                    ME.controls("Zombie Token", 0),
                ]),
        ];
}
