// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Dragon {5}{U}{U}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Lightning Breath — When this creature enters, until your next turn, target creature an opponent
//! controls gets -3/-0, up to one other target creature gets -2/-0, and up to one other target
//! creature gets -1/-0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlueDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .distinct(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::UntilYourNextTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(-2, 0)],
                Duration::UntilYourNextTurn,
            ),
            modify(
                nth_target(2),
                &[Modification::ModifyPt(-1, 0)],
                Duration::UntilYourNextTurn,
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Lightning Breath")])
    .card();
