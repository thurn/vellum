// Generated from the card store by `just card header`: notes go below the end marker.
//! Fraying Omnipotence {3}{B}{B}
//! Sorcery
//!
//! Each player loses half their life, then discards half the cards in their hand, then sacrifices
//! half the creatures they control of their choice. Round up each time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrayingOmnipotence
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Half {
                    of: &Amount::Life(Players::ThatPlayer),
                    round_up: true,
                },
            },
        ),
        // Every player chooses, then all the cards are discarded at once.
        Effect::Discard {
            player: each_player(),
            count: Amount::Half {
                of: &Amount::Count(&hand_of(&Players::ThatPlayer)),
                round_up: true,
            },
        },
        // Every player chooses, then all the creatures are sacrificed at once.
        sacrifice_half(
            Players::EachPlayer,
            Filter::Types(Types::CREATURE),
            &Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::CREATURE),
            )),
            true,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Then]).refers(&[
        (0, Reference::The(ReferenceNoun::Card)),
        (1, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FRAYING: &str = Card::FrayingOmnipotence;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 101.4: "Then the actions happen simultaneously." Three cards and two cards, so the
        // players discard two and one.
        Scenario::new("Each player chooses half their own hand before any card is discarded")
            .battlefield(P0, &[Card::Swamp; 5])
            .hand(P0, &[FRAYING, Prop::Vanilla, Prop::Flier, Card::Island])
            .hand(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(FRAYING),
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.picks(Prop::Flier),
                ME.has_cards(Zone::Hand, 3),
                THEM.picks(Prop::Flier),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
