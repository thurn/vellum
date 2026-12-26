// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Grudge {B}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a nonland permanent.
//! Each opponent chooses a permanent they control that shares a card type with the sacrificed
//! permanent and sacrifices it.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalGrudge
    .additional_cost(&[CostPart::sacrifice(nonland())])
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(
            Players::EachOpponent,
            Filter::SharesCardTypeWith(&Objects::Paid(CostAction::Sacrifice)),
            1,
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRUDGE: &str = Card::FatalGrudge;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "each opponent sacrifices one permanent of a type the sacrificed artifact creature had",
    )
    .seats(3)
    .hand(P0, &[GRUDGE])
    .battlefield(P0, &[Card::Swamp, Card::Mountain, Prop::ColorlessCreature])
    .battlefield(P1, &[Prop::Artifact, Prop::Vanilla])
    .battlefield(P2, &[Prop::NonbasicLand, Prop::Vanilla])
    .library(P0, &[Card::Forest])
    .actions(&[
        ME.casts(GRUDGE),
        Resolve,
        THEM.picks(Prop::Artifact),
        THEM.controls(Prop::Artifact, 0),
        THEM.controls(Prop::Vanilla, 1),
        Player(P2).controls(Prop::NonbasicLand, 1),
        Player(P2).controls(Prop::Vanilla, 0),
        ME.has_cards(Zone::Hand, 1),
    ])];
}
