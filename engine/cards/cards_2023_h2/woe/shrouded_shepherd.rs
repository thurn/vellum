// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrouded Shepherd {1}{W}
//! Creature — Spirit Warrior, 2/2
//!
//! When this creature enters, target creature you control gets +2/+2 until end of turn.
//!
//! Cleave Shadows {1}{B}
//! Sorcery — Adventure
//!
//! Creatures your opponents control get -1/-1 until end of turn. (Then exile this card. You may
//! cast the creature later from exile.)
// End of the generated card header.
// Phase draft e67803ef7875: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ShroudedShepherd,
    PrintedShape::ShroudedShepherd,
    &[
        Printed::ShroudedShepherd.abilities(&[Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))]),
        Printed::CleaveShadows.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))]),
    ],
);
