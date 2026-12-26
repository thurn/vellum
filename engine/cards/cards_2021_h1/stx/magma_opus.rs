// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Opus {6}{U}{R}
//! Instant
//!
//! Magma Opus deals 4 damage divided as you choose among any number of targets. Tap two target
//! permanents. Create a 4/4 blue and red Elemental creature token. Draw two cards.
//! {U/R}{U/R}, Discard this card: Create a Treasure token.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Magma Opus
use crate::tokens::TREASURE;
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::MagmaOpus
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::any_target().range(0, 4),
                TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any),
            ])
            .effect(&sequence(&[
                deal_divided(4),
                Effect::Tap(nth_target(1)),
                create_tokens(you(), &ELEMENTAL, 1),
                draw(you(), 2),
            ])),
        Ability::activated(Cost::of(mana("{U/R}{U/R}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop, Join::Stop])])
    .card()
    .creating(&[&ELEMENTAL, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OPUS: &str = Card::MagmaOpus;
    const ELEMENTAL_TOKEN: &str = "Elemental Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Magma Opus deals all 4 damage to one player, taps two, makes a token and draws two",
    )
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[OPUS])
    .library(P0, &[Card::Island, Card::Island, Card::Island])
    .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
    .actions(&[
        ME.casts(OPUS),
        ME.target_count(1),
        ME.targets_player(THEM),
        ME.targets(Prop::Flier),
        ME.targets(Prop::Vanilla),
        Resolve,
        THEM.life(16),
        THEM.tapped(Prop::Flier, 1),
        THEM.tapped(Prop::Vanilla, 1),
        ME.controls(ELEMENTAL_TOKEN, 1),
        ME.token_pt(ELEMENTAL_TOKEN, 4, 4),
        ME.has_cards(Zone::Hand, 2),
    ])];
}
