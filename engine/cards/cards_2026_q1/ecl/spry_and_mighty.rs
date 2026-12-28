// Generated from the card store by `just card header`: notes go below the end marker.
//! Spry and Mighty {4}{G}
//! Sorcery
//!
//! Choose exactly two creatures you control. You draw X cards and the chosen creatures get +X/+X
//! and gain trample until end of turn, where X is the difference between the chosen creatures'
//! powers.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(creature_you_control());

/// "The difference between the chosen creatures' powers", found before anything changes them.
static DIFFERENCE: Amount = Amount::AbsoluteDifference(
    &Amount::Greatest(Stat::Power, &those()),
    &Amount::Least(Stat::Power, &those()),
);

/// The spell does nothing for a player who controls fewer than two creatures (the card's ruling).
/// The chosen creatures get their bonus before the draw, because the instruction after a draw acts
/// on the cards drawn. X is already found, so the order changes neither.
pub static CARD: CardDef = Printed::SpryAndMighty
    .abilities(&[Ability::spell().effect(&if_then(
        Condition::Compare(
            Amount::Count(&YOUR_CREATURES),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ),
        &sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: YOUR_CREATURES,
                count: Amount::Fixed(2),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            with_saved_count(
                &DIFFERENCE,
                &sequence(&[
                    modify(
                        those(),
                        &[
                            Modification::plus_pt_by(&Amount::Carried, &Amount::Carried),
                            Modification::AddKeywords(Keywords::TRAMPLE),
                        ],
                        Duration::EndOfTurn,
                    ),
                    Effect::Draw {
                        player: you(),
                        count: Amount::Carried,
                    },
                ]),
            ),
        ]),
    ))])
    .card();
