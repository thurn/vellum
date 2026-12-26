// Generated from the card store by `just card header`: notes go below the end marker.
//! And They Shall Know No Fear {1}{W}
//! Instant
//!
//! Choose a creature type. Creatures you control of the chosen type get +1/+0 and gain
//! indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 494b0c738da3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AndTheyShallKnowNoFear
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
