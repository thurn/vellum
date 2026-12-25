// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshless Gladiator {1}{B}
//! Creature — Phyrexian Skeleton, 2/2
//!
//! Corrupted — {2}{B}: Return this card from your graveyard to the battlefield tapped. You lose 1
//! life. Activate only if an opponent has three or more poison counters.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::FleshlessGladiator
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .only_if(&CORRUPTED)
        .in_graveyard()
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            lose_life(you(), 1),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card();
