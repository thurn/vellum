// Generated from the card store by `just card header`: notes go below the end marker.
//! Ride the Avalanche {G}{U}
//! Instant
//!
//! The next spell you cast this turn can be cast as though it had flash. When you next cast a spell
//! this turn, put X +1/+1 counters on up to one target creature, where X is the mana value of that
//! spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RideTheAvalanche
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                    players: you(),
                    flash: &RuleChange {
                        players: Players::You,
                        what: Governed::CastSpells(Filter::Any),
                        when: When::AsInstant,
                    },
                    cant_be_countered: false,
                    enters_with: None,
                }),
            )),
            delay(1),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any).next_this_turn())
            .where_x()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::ManaValue(Objects::TriggeredOn),
            }),
    ])
    .card();
