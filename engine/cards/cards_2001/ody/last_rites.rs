// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Rites {2}{B}
//! Sorcery
//!
//! Discard any number of cards. Target player reveals their hand, then you choose a nonland card
//! from it for each card discarded this way. That player discards those cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastRites
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard_up_to(you(), u8::MAX),
            reveal(hand_of(&target_player())),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &target_player(), nonland()),
                count: Amount::DiscardedThisWayBy(Players::You),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            discard_cards(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("discarding nothing chooses no card")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::LastRites, Card::Forest])
            .hand(P1, &[Prop::Instant, Prop::Sorcery])
            .actions(&[
                ME.casts(Card::LastRites),
                ME.targets_player(THEM),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Hand, Card::Forest, 1),
                THEM.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        Scenario::new("one card discarded takes one nonland card")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::LastRites, Card::Forest])
            .hand(P1, &[Prop::Instant, Prop::Sorcery, Card::Mountain])
            .actions(&[
                ME.casts(Card::LastRites),
                ME.targets_player(THEM),
                Resolve,
                ME.picks_up_to(Card::Forest),
                ME.picks(Prop::Sorcery),
                THEM.has(Zone::Graveyard, Prop::Sorcery, 1),
                THEM.has(Zone::Hand, Prop::Sorcery, 0),
                THEM.has(Zone::Hand, Prop::Instant, 1),
                THEM.has(Zone::Hand, Card::Mountain, 1),
            ]),
    ];
}
