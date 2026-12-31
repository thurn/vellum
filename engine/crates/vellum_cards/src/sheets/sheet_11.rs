//! Mystic Doom Sandwich.

use super::prelude::*;

/// "For each creature blocking it".
static BLOCKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::InCombatWith(CombatSide::Blocking, &this()),
])));

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })],
    &[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesBlocked { by: None },
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(&BLOCKERS, &BLOCKERS)],
            Duration::EndOfTurn,
        )),
    ],
);
