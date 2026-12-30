// Generated from the card store by `just card header`: notes go below the end marker.
//! Council Guardian {5}{W}
//! Creature — Giant Soldier, 5/5
//!
//! Will of the council — When this creature enters, starting with you, each player votes for blue,
//! black, red, or green. This creature gains protection from each color with the most votes or tied
//! for most votes.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLUE_LEADS: Condition = Condition::All(&[
    Condition::Compare(Amount::Votes(0), Comparison::AtLeast, Amount::Votes(1)),
    Condition::Compare(Amount::Votes(0), Comparison::AtLeast, Amount::Votes(2)),
    Condition::Compare(Amount::Votes(0), Comparison::AtLeast, Amount::Votes(3)),
]);
const BLACK_LEADS: Condition = Condition::All(&[
    Condition::Compare(Amount::Votes(1), Comparison::AtLeast, Amount::Votes(0)),
    Condition::Compare(Amount::Votes(1), Comparison::AtLeast, Amount::Votes(2)),
    Condition::Compare(Amount::Votes(1), Comparison::AtLeast, Amount::Votes(3)),
]);
const RED_LEADS: Condition = Condition::All(&[
    Condition::Compare(Amount::Votes(2), Comparison::AtLeast, Amount::Votes(0)),
    Condition::Compare(Amount::Votes(2), Comparison::AtLeast, Amount::Votes(1)),
    Condition::Compare(Amount::Votes(2), Comparison::AtLeast, Amount::Votes(3)),
]);
const GREEN_LEADS: Condition = Condition::All(&[
    Condition::Compare(Amount::Votes(3), Comparison::AtLeast, Amount::Votes(0)),
    Condition::Compare(Amount::Votes(3), Comparison::AtLeast, Amount::Votes(1)),
    Condition::Compare(Amount::Votes(3), Comparison::AtLeast, Amount::Votes(2)),
]);

pub static CARD: CardDef = Printed::CouncilGuardian
    .abilities(&[when_enters(&Effect::vote(
        &["blue", "black", "red", "green"],
        &sequence(&[
            if_then(
                BLUE_LEADS,
                &modify(
                    this(),
                    &[Modification::AddProtection(Protection::Colors(
                        Colors::BLUE,
                    ))],
                    Duration::Indefinite,
                ),
            ),
            if_then(
                BLACK_LEADS,
                &modify(
                    this(),
                    &[Modification::AddProtection(Protection::Colors(
                        Colors::BLACK,
                    ))],
                    Duration::Indefinite,
                ),
            ),
            if_then(
                RED_LEADS,
                &modify(
                    this(),
                    &[Modification::AddProtection(Protection::Colors(Colors::RED))],
                    Duration::Indefinite,
                ),
            ),
            if_then(
                GREEN_LEADS,
                &modify(
                    this(),
                    &[Modification::AddProtection(Protection::Colors(
                        Colors::GREEN,
                    ))],
                    Duration::Indefinite,
                ),
            ),
        ]),
    ))])
    .card();
