// Generated from the card store by `just card header`: notes go below the end marker.
//! Planetary Annihilation {3}{R}{R}
//! Sorcery
//!
//! Each player chooses six lands they control, then sacrifices the rest. Planetary Annihilation
//! deals 6 damage to each creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanetaryAnnihilation
    .abilities(&[Ability::spell().effect(&sequence(&[
        keep_amount_and_sacrifice_rest(
            Players::EachPlayer,
            Filter::Types(Types::LAND),
            Amount::Fixed(6),
        ),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::Fixed(6),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("keeps six lands, skips player with fewer, deals 6 to creatures")
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Plains,
                        Card::Island,
                    ],
                )
                .battlefield(
                    P1,
                    &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
                )
                .hand(P0, &[Card::PlanetaryAnnihilation])
                .actions(&[
                    ME.casts(Card::PlanetaryAnnihilation),
                    Resolve,
                    ME.picks(Card::Mountain),
                    ME.picks(Card::Mountain),
                    ME.picks(Card::Mountain),
                    ME.picks(Card::Mountain),
                    ME.picks(Card::Mountain),
                    ME.picks(Card::Plains),
                    ME.controls(Card::Island, 0),
                    ME.has(Zone::Graveyard, Card::Island, 1),
                    THEM.controls(Card::Forest, 4),
                ]),
        ];
}
