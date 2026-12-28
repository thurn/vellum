// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Courser {4}{R}{R}
//! Creature — Dragon, 6/5
//!
//! Flying
//! When this creature enters, you may put a commander you own from the command zone onto the
//! battlefield. It gains haste. Return it to the command zone at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The delayed trigger carries the commander, so it does nothing to one that has left the
/// battlefield, even if it came back as a new object.
pub static CARD: CardDef = Printed::HellkiteCourser
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                your_commander_in_command_zone(),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(
                Condition::OnBattlefield(those()),
                &sequence(&[
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_command_zone(carried_object())),
    ])
    .card();
