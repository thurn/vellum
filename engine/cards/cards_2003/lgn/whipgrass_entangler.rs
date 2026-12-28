// Generated from the card store by `just card header`: notes go below the end marker.
//! Whipgrass Entangler {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! {1}{W}: Until end of turn, target creature gains "This creature can't attack or block unless its
//! controller pays {1} for each Cleric on the battlefield."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhipgrassEntangler
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CombatCostOnBy(
            Objects::This,
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
        ),
        when: When::AsUsual,
    })])
    .card();
