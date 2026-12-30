// Generated from the card store by `just card header`: notes go below the end marker.
//! Burnt Offering {B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Add X mana in any combination of {B} and/or {R}, where X is the sacrificed creature's mana
//! value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurntOffering
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[
        Ability::spell().effect(&Effect::Mana(ManaGain::InAnyCombination {
            player: you(),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
            colors: Colors::BLACK.union(Colors::RED),
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::BurntOffering;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Burnt Offering's mana from a sacrificed creature pays for a black and red spell",
    )
    .battlefield(P0, &[Card::Swamp, Prop::Vanilla])
    .hand(P0, &[CARD_NAME, Card::Terminate])
    .battlefield(P1, &[Prop::GreenCreature])
    .interaction(&[Card::Terminate])
    .actions(&[
        ME.casts(CARD_NAME),
        Resolve,
        ME.chooses_color(Colors::BLACK),
        ME.chooses_color(Colors::RED),
        ME.casts(Card::Terminate),
        Resolve,
        THEM.controls(Prop::GreenCreature, 0),
    ])];
}
