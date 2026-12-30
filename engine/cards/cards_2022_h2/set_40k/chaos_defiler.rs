// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Defiler {3}{B}{R}
//! Artifact Creature — Demon Construct, 5/4
//!
//! Trample
//! Battle Cannon — When this creature enters or dies, for each opponent, choose a nonland permanent
//! that player controls. Destroy one of them chosen at random.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Battle Cannon".
static BATTLE_CANNON: Effect = sequence(&[
    Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
        players: Players::EachOpponent,
        among: nonland(),
        prompt: Prompt::new(Purpose::Choose).most(1),
    }),
    // An indestructible permanent is never the one picked (ruling of 2022-10-07).
    choose_at_random(Objects::Matching(
        &those(),
        Filter::Not(&Filter::Keywords(Keywords::INDESTRUCTIBLE)),
    )),
    destroy(those()),
]);

pub static CARD: CardDef = Printed::ChaosDefiler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&BATTLE_CANNON),
        Ability::triggered(&Trigger::DIES)
            .effect(&BATTLE_CANNON)
            .in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Battle Cannon")])
    .card();
