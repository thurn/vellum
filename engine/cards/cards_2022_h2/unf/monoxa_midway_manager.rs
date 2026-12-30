// Generated from the card store by `just card header`: notes go below the end marker.
//! Monoxa, Midway Manager {2}{B}{R}
//! Legendary Creature — Vampire Employee, 3/3
//!
//! Whenever you roll a 3 or higher, Monoxa gains first strike until end of turn. If the roll was 4
//! or higher, it gains menace until end of turn. If the roll was 5 or higher, it gains lifelink
//! until end of turn.
//! {6}: Roll a six-sided die.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonoxaMidwayManager
    .abilities(&[
        Ability::triggered(&Trigger::rolled_at_least(Players::You, 3)).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::RolledAtLeast(4),
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::MENACE)],
                    Duration::EndOfTurn,
                ),
            ),
            if_then(
                Condition::RolledAtLeast(5),
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::activated(Cost::of(mana("{6}"), &[])).effect(&Effect::roll_dice(
            &Amount::Fixed(1),
            6,
            &[],
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
