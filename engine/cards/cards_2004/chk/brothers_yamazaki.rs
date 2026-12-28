// Generated from the card store by `just card header`: notes go below the end marker.
//! Brothers Yamazaki {2}{R}
//! Legendary Creature — Human Samurai, 2/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! If there are exactly two permanents named Brothers Yamazaki on the battlefield, the "legend
//! rule" doesn't apply to them.
//! Each other creature named Brothers Yamazaki gets +2/+2 and has haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAMED: Objects = permanents(Filter::Named("Brothers Yamazaki"));

pub static CARD: CardDef = Printed::BrothersYamazaki
    .abilities(&[
        Ability::bushido(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(NAMED),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&NAMED),
            Comparison::Equal,
            Amount::Fixed(2),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Named("Brothers Yamazaki"),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .card();
