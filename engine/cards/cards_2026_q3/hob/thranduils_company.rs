// Generated from the card store by `just card header`: notes go below the end marker.
//! Thranduil's Company {2}{G}{U}
//! Creature — Elf Soldier, 3/4
//!
//! As long as you control another Elf, you may play an additional land on each of your turns.
//! Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you
//! control. It gains vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDFALL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
const ANOTHER_ELF: Condition = exists(&Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Elf),
    Filter::Whose(&Players::You),
]))));

pub static CARD: CardDef = Printed::ThranduilsCompany
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        })
        .only_if(&ANOTHER_ELF),
        Ability::triggered(&LANDFALL)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 2),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
