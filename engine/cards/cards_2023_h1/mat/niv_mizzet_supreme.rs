// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Supreme {W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Avatar, 5/5
//!
//! Flying, hexproof from monocolored
//! Each instant and sorcery card in your graveyard that's exactly two colors has jump-start. (You
//! may cast that card from your graveyard by discarding a card in addition to paying its other
//! costs. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetSupreme
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF_FROM_MONOCOLORED))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            instant_or_sorcery(),
            Filter::InZone(Zone::Graveyard),
            yours(),
            two_colors(),
        ])),
        modifications: &[Modification::GrantJumpStart],
        condition: None,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Niv-Mizzet, Supreme lets a two-color instant be cast with jump-start")
                .interaction(&[Card::LightningHelix])
                .battlefield(P0, &[Card::NivMizzetSupreme, Card::Plains, Card::Mountain])
                .hand(P0, &[Card::Island])
                .graveyard(P0, &[Card::LightningHelix])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::LightningHelix,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE.with_keyed(0),
                    },
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    ME.life(23),
                    ME.has(Zone::Exile, Card::LightningHelix, 1),
                ]),
        ];
}
