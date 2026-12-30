// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin's Mastery {4}
//! Enchantment
//!
//! Whenever you cast a colorless creature spell, manifest the top card of your library. (Put it
//! onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if
//! it's a creature card.)
//! Whenever you attack with creatures with total power 6 or greater, you may turn a face-down
//! creature you control face up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORLESS_CREATURE: Filter = Filter::All(&[Filter::Colorless, creature()]);
/// "A face-down creature you control".
const FACE_DOWN: Objects = permanents(Filter::All(&[creature(), yours(), Filter::FaceDown]));

pub static CARD: CardDef = Printed::UginsMastery
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, COLORLESS_CREATURE) })
            .effect(&Effect::manifest_top(&Players::You, 1)),
        Ability::triggered(&const { Trigger::attack(Players::You) })
            .triggers_while(&Condition::AttackedWithTotalPower(Players::You, 6))
            .effect(&sequence(&[
                may_choose(you(), FACE_DOWN, Prompt::new(Purpose::Choose).most(1)),
                turn_face_up(those()),
            ])),
    ])
    .card();
