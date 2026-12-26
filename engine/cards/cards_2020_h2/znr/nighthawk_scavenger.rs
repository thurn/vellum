// Generated from the card store by `just card header`: notes go below the end marker.
//! Nighthawk Scavenger {1}{B}{B}
//! Creature — Vampire Rogue, 1+*/3
//!
//! Flying, deathtouch, lifelink
//! Nighthawk Scavenger's power is equal to 1 plus the number of card types among cards in your
//! opponents' graveyards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NighthawkScavenger
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Plus(
            1,
            &Amount::Distinct(Quality::CardType, &graveyard_of(&Players::EachOpponent)),
        ))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NIGHTHAWK: &str = Card::NighthawkScavenger;

    pub const SCENARIOS: &[Scenario] = &[
        // Only opponents' graveyards count, and each card type once: two creature cards and an
        // instant are two types. The sorcery in P0's own graveyard counts for nothing.
        Scenario::new("Nighthawk Scavenger counts card types in its opponents' graveyards")
            .battlefield(P0, &[NIGHTHAWK])
            .hand(P0, &[Card::Swamp])
            .graveyard(P0, &[Prop::Sorcery])
            .graveyard(P1, &[Prop::Flier, Prop::Flier, Prop::Instant])
            .actions(&[ME.pt(NIGHTHAWK, 3, 3)]),
        // The graveyards of two opponents are counted together: an instant in each and a
        // sorcery make two card types.
        Scenario::new("Nighthawk Scavenger counts the union of two opponents' graveyards")
            .seats(3)
            .battlefield(P0, &[NIGHTHAWK])
            .hand(P0, &[Card::Swamp])
            .graveyard(P1, &[Prop::Instant])
            .graveyard(P2, &[Prop::Instant, Prop::Sorcery])
            .actions(&[ME.pt(NIGHTHAWK, 3, 3)]),
        // Its definition works in a hand as well.
        Scenario::new("Nighthawk Scavenger has its power in a hand")
            .hand(P0, &[NIGHTHAWK, Card::Swamp])
            .graveyard(P1, &[Prop::Instant])
            .actions(&[ME.pt_in(Zone::Hand, NIGHTHAWK, 2, 3)]),
    ];
}
