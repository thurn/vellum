// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr's Cry {W}{W}
//! Sorcery
//!
//! Exile all white creatures. For each creature exiled this way, its controller draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrsCry
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ]))),
        // Each player draws for the creatures they controlled, which may not be theirs.
        for_each_player(
            each_player(),
            &Effect::Draw {
                player: that_player(),
                count: Amount::ThoseOf(that_player()),
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRY: &str = Card::MartyrsCry;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature is the opponent's card, taken with Control Magic, so the caster draws.
        Scenario::new("Martyr's Cry draws for the controller of a stolen creature")
            .interaction(&[Card::ControlMagic])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::ControlMagic, CRY])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.casts(CRY),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.has(Zone::Hand, Card::Island, 0),
                THEM.has(Zone::Exile, Prop::GreenWhiteCreature, 1),
            ]),
    ];
}
