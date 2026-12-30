// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Shadows {1}{B}{B}
//! Creature — Wall, 0/1
//!
//! Defender (This creature can't attack.)
//! Prevent all damage that would be dealt to this creature by creatures it's blocking.
//! This creature can't be the target of spells that can target only Walls or of abilities that can
//! target only Walls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::WallOfShadows
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::BlockedBy, &this()),
                ]),
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedByOnly(Objects::This, &Filter::Subtype(Subtype::Wall)),
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
