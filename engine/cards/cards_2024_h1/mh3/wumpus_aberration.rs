// Generated from the card store by `just card header`: notes go below the end marker.
//! Wumpus Aberration {3}{G}
//! Creature — Eldrazi Beast, 6/6
//!
//! Devoid (This card has no color.)
//! When you cast this spell, if {C} wasn't spent to cast it, target opponent may put a creature
//! card from their hand onto the battlefield.
//! Trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const CREATURE_FROM_HAND: PutOnto = PutOnto {
    objects: those(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::WumpusAberration
    .keywords(Keywords::DEVOID.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .only_if(&Condition::Not(&Condition::SpentMana(mana("{C}"))))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            may_choose(
                target_player(),
                cards_in(Zone::Hand, &Players::Target(SpecIx::new(0)), creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&CREATURE_FROM_HAND),
        ]))])
    .card();
