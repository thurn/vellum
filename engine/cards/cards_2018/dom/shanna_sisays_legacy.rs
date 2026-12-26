// Generated from the card store by `just card header`: notes go below the end marker.
//! Shanna, Sisay's Legacy {G}{W}
//! Legendary Creature — Human Warrior, 0/0
//!
//! Shanna can't be the target of abilities your opponents control.
//! Shanna gets +1/+1 for each creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShannaSisaysLegacy
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CantTargetWithAbilities(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
