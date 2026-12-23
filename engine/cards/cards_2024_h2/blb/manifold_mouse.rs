// Generated from the card store by `just card header`: notes go below the end marker.
//! Manifold Mouse {1}{R}
//! Creature — Mouse Soldier, 1/2
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! At the beginning of combat on your turn, target Mouse you control gains your choice of double
//! strike or trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MOUSE_CHOICE: [Modification; 2] = [
    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
    Modification::AddKeywords(Keywords::TRAMPLE),
];

pub static CARD: CardDef = Printed::ManifoldMouse
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Mouse),
                yours(),
            ])))
            .effect(&modify_by_choice(
                target(),
                &MOUSE_CHOICE,
                Duration::EndOfTurn,
            )),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
