// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowner of Truth {5}{G/U}{G/U}
//! Creature — Eldrazi, 7/6
//!
//! Devoid (This card has no color.)
//! When you cast this spell, if {C} was spent to cast it, create two 0/1 colorless Eldrazi Spawn
//! creature tokens with "Sacrifice this token: Add {C}."
//!
//! Drowned Jungle
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = card_with_shape(
    Card::DrownerOfTruth,
    PrintedShape::DrownerOfTruth,
    &[
        Printed::DrownerOfTruth
            .keywords(Keywords::DEVOID)
            .abilities(&[Ability::triggered(&Trigger::CAST)
                .on_the_stack()
                .only_if(&Condition::SpentMana(mana("{C}")))
                .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 2))]),
        Printed::DrownedJungle.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b01_0010,
                amount: 1,
            }),
        ]),
    ],
)
.creating(&[&ELDRAZI_SPAWN]);
