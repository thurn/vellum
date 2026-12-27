// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasm Capture {G}{G}{U}{U}
//! Instant
//!
//! Counter target spell. At the beginning of your next first main phase, add X mana in any
//! combination of colors, where X is that spell's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlasmCapture
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                counter(target()),
                delay_carrying(1, Amount::ManaValue(target())),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You).next())
            .effect(&add_mana_in_any_combination(you(), carried())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
