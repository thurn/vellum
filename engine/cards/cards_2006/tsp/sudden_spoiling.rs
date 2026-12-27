// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Spoiling {1}{B}{B}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Until end of turn, creatures target player controls lose all abilities and have base power and
//! toughness 0/2.
// End of the generated card header.
// Provisional (unread 2d1ce39e51ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenSpoiling
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&modify(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                &[
                    Modification::LoseAllAbilities,
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(2)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
