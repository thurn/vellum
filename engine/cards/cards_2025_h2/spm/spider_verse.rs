// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Verse {3}{R}{R}
//! Enchantment
//!
//! The "legend rule" doesn't apply to Spiders you control.
//! Whenever you cast a spell from anywhere other than your hand, you may copy it. If you do, you
//! may choose new targets for the copy. If the copy is a permanent spell, it gains haste. Do this
//! only once each turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPIDERS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Spider), yours()]));
/// A copy of an instant or sorcery spell gains nothing.
const PERMANENT_SPELL: Filter = Filter::Types(Types::PERMANENT);

pub static CARD: CardDef = Printed::SpiderVerse
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(SPIDERS_YOU_CONTROL),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts_outside_hand(Players::You, Filter::Any))
            .effect(&may(
                you(),
                &sequence(&[
                    copy_spell(Objects::TriggeredOn),
                    if_then(
                        Condition::Is(those(), PERMANENT_SPELL),
                        &modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::Indefinite,
                        ),
                    ),
                ]),
            ))
            .do_only_once_each_turn(),
    ])
    .card();
