// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Warcraft {2}{W}
//! Instant
//!
//! Creatures you control get +0/+2 until end of turn.
//! Threshold — If there are seven or more cards in your graveyard, choose a color. Creatures you
//! control also gain protection from the chosen color until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

const TOUGHER: Effect = modify(
    permanents(creature_you_control()),
    &[Modification::ModifyPt(0, 2)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::AvenWarcraft
    .abilities(&[Ability::spell().effect(&sequence(&[
        TOUGHER,
        if_then(
            THRESHOLD,
            &sequence(&[
                choose_value(you(), ChosenKind::Color),
                modify(
                    permanents(creature_you_control()),
                    &[Modification::AddProtection(Protection::ChosenColor)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Threshold")])
    .card();
