// Generated from the card store by `just card header`: notes go below the end marker.
//! Rag Man {2}{B}{B}
//! Creature — Human Minion, 2/1
//!
//! {B}{B}{B}, {T}: Target opponent reveals their hand and discards a creature card at random.
//! Activate only during your turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagMan
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose_at_random(cards_in(Zone::Hand, &target_player(), creature())),
                discard_cards(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    // The creature card is the only one that can be discarded at random.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new("only the creature card is discarded")
        .permanents(P0, &[Permanent::new(Card::RagMan)])
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P1, &[Prop::Vanilla, Prop::Instant])
        .actions(&[
            Action::activate(P0, Card::RagMan, 0),
            Action::Resolve,
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
        ])];
}
