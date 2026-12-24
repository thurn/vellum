// Generated from the card store by `just card header`: notes go below the end marker.
//! Snowmelt Stag {3}{U}
//! Creature — Elemental Elk, 2/5
//!
//! Vigilance
//! During your turn, this creature has base power and toughness 5/2.
//! {5}{U}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowmeltStag
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(you())),
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(5),
                &Amount::Fixed(2),
            )],
        }),
        Ability::activated(Cost::mana(mana("{5}{U}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
