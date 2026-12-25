// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Whelp {2}{R}{R}
//! Creature — Dragon, 2/3
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn. If this ability has been activated four or more
//! times this turn, sacrifice this creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonWhelp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            if_then(
                Condition::ActivatedAtLeastThisTurn(4),
                &delay_with(1, this()),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
