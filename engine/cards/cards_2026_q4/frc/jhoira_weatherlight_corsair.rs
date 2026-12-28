// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira, Weatherlight Corsair {4}{B}{B}
//! Legendary Creature — Human Pirate, 4/5
//!
//! Whenever Jhoira enters or attacks, target opponent reveals cards from the top of their library
//! until they reveal a historic permanent card. You put that card onto the battlefield under your
//! control and lose life equal to that permanent's mana value. That player puts the rest of the
//! revealed cards on the bottom of their library in a random order. (Artifacts, legendaries, and
//! Sagas are historic.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HISTORIC_PERMANENT: Filter =
    Filter::All(&[Filter::Historic, Filter::Types(Types::PERMANENT)]);

pub static CARD: CardDef = Printed::JhoiraWeatherlightCorsair
    .abilities(
        &[Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::RevealUntil {
                    player: target_player(),
                    filter: HISTORIC_PERMANENT,
                    then: Some(&Revealed::new(
                        PutTo::BattlefieldUnderYours { tapped: false },
                        LibraryRest::Bottom(LibraryOrder::Random),
                    )),
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(Objects::Those),
                },
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Jhoira takes the first historic permanent and you lose its mana value")
                .hand(P0, &[Card::JhoiraWeatherlightCorsair])
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .library(P1, &[Card::Island, Card::IsamaruHoundOfKonda, Card::Island])
                .actions(&[
                    ME.casts(Card::JhoiraWeatherlightCorsair),
                    Resolve,
                    Resolve,
                    ME.life(19),
                    THEM.has(Zone::Battlefield, Card::IsamaruHoundOfKonda, 1),
                    ME.life(19),
                ]),
        ];
}
