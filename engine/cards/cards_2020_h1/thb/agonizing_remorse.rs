// Generated from the card store by `just card header`: notes go below the end marker.
//! Agonizing Remorse {1}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it or a card from their
//! graveyard. Exile that card. You lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAND: Objects = cards_in(Zone::Hand, &target_player(), nonland());

pub static CARD: CardDef = Printed::AgonizingRemorse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                Objects::And(&HAND, &graveyard_of(&target_player())),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            lose_life(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Agonizing Remorse exiles a nonland card from a hand")
            .hand(P0, &[Card::AgonizingRemorse])
            .battlefield(P0, &[Card::Swamp; 2])
            .hand(P1, &[Card::Island, Prop::Artifact])
            .graveyard(P1, &[Card::Plains])
            .actions(&[
                ME.casts(Card::AgonizingRemorse),
                Resolve,
                ME.picks(Prop::Artifact),
                THEM.has(Zone::Exile, Prop::Artifact, 1),
                THEM.has(Zone::Hand, Card::Island, 2),
                THEM.has(Zone::Graveyard, Card::Plains, 1),
                ME.life(19),
            ]),
        Scenario::new("Agonizing Remorse exiles a land card from a graveyard")
            .hand(P0, &[Card::AgonizingRemorse])
            .battlefield(P0, &[Card::Swamp; 2])
            .hand(P1, &[Card::Island])
            .graveyard(P1, &[Card::Plains, Prop::Vanilla])
            .actions(&[
                ME.casts(Card::AgonizingRemorse),
                Resolve,
                ME.picks(Card::Plains),
                THEM.has(Zone::Exile, Card::Plains, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.life(19),
            ]),
        Scenario::new("Agonizing Remorse with nothing to choose only loses life")
            .hand(P0, &[Card::AgonizingRemorse])
            .battlefield(P0, &[Card::Swamp; 2])
            .hand(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::AgonizingRemorse),
                Resolve,
                THEM.has(Zone::Hand, Card::Island, 1),
                ME.life(19),
            ]),
    ];
}
