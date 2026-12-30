// Generated from the card store by `just card header`: notes go below the end marker.
//! Shantotto, Tactician Magician {1}{U}{R}
//! Legendary Creature — Dwarf Wizard, 0/4
//!
//! Whenever you cast a noncreature spell, Shantotto gets +X/+0 until end of turn, where X is the
//! amount of mana spent to cast that spell. If X is 4 or more, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPENT: Amount = Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn));

pub static CARD: CardDef = Printed::ShantottoTacticianMagician
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            modify(
                this(),
                &[Modification::plus_pt_by(&SPENT, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &draw(you(), 1),
            ),
        ])),
    ])
    .card();
