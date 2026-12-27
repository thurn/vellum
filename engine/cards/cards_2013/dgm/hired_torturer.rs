// Generated from the card store by `just card header`: notes go below the end marker.
//! Hired Torturer {2}{B}
//! Creature — Human Rogue, 2/3
//!
//! Defender
//! {3}{B}, {T}: Target opponent loses 2 life, then reveals a card at random from their hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiredTorturer
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                choose_at_random(hand_of(&target_player())),
                reveal(those()),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TORTURER: &str = Card::HiredTorturer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the opponent loses 2 life and keeps the card they reveal")
                .battlefield(
                    P0,
                    &[TORTURER, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
                )
                .hand(P1, &[Prop::Instant])
                .actions(&[
                    ME.activates(TORTURER, 0),
                    Resolve,
                    THEM.life(18),
                    THEM.has(Zone::Hand, Prop::Instant, 1),
                ]),
        ];
}
