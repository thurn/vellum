// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, White Rider {3}{W}
//! Legendary Creature — Avatar Wizard, 3/3
//!
//! Vigilance
//! Whenever you cast a spell, creatures you control get +1/+0 until end of turn. Scry 1.
//! When Gandalf dies, you may put it into its owner's library fifth from the top.
// End of the generated card header.
// Provisional (unread c0541dd00d37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GandalfWhiteRider
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ])),
        Ability::triggered(&Trigger::DIES).effect(&may(
            you(),
            &put_into_library(that_card_from_your_graveyard(), LibraryPosition::FromTop(5)),
        )),
    ])
    .card();
