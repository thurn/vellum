// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulcan Mind-Meld {U}
//! Sorcery
//!
//! Target opponent looks at the top card of your library, then exiles it face down. You look at the
//! top two cards of their library, then exile them face down. For each card exiled this way, the
//! player who exiled it may play it for as long as it remains exiled. Mana of any type can be spent
//! to cast spells this way.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulcanMindMeld
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            dig_face_down(target_player(), &Players::You, 1, 1),
            permit_cast(
                target_player(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
            dig_face_down(you(), &target_player(), 2, 2),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each player exiles from the other's library and you may play yours")
                .hand(P0, &[Card::VulcanMindMeld])
                .battlefield(P0, &[Card::Island])
                .library(P0, &[Card::Mountain, Card::Swamp])
                .library(P1, &[Card::Forest, Card::Plains, Card::Island])
                .actions(&[
                    ME.casts(Card::VulcanMindMeld),
                    Resolve,
                    ME.picks(Card::Forest),
                    ME.has(Zone::Exile, Card::Mountain, 1),
                    THEM.has(Zone::Exile, Card::Forest, 1),
                    THEM.has(Zone::Exile, Card::Plains, 1),
                    ME.plays(Card::Forest),
                    ME.controls(Card::Forest, 1),
                ]),
        ];
}
