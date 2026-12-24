// Generated from the card store by `just card header`: notes go below the end marker.
//! Violent Urge {R}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike until end of turn.
//! Delirium — If there are four or more card types among cards in your graveyard, that creature
//! gains double strike until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::ViolentUrge
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            if_then(
                DELIRIUM,
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
