// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Slug {1}{G}{G}
//! Creature — Slug, 2/4
//!
//! Whenever this creature blocks or becomes blocked, you may pay {1}{G}. If you do, this creature
//! gains first strike until end of turn. Otherwise, each creature blocking or blocked by this
//! creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIRST_STRIKE: &[Modification] = &[Modification::AddKeywords(Keywords::FIRST_STRIKE)];

pub static CARD: CardDef = Printed::SpittingSlug
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&sequence(&[
            may_pay(you(), mana("{1}{G}")),
            if_else(
                if_you_do(),
                &modify(this(), FIRST_STRIKE, Duration::EndOfTurn),
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Either, &this()),
                    ])),
                    FIRST_STRIKE,
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
