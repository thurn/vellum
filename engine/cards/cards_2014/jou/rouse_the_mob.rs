// Generated from the card store by `just card header`: notes go below the end marker.
//! Rouse the Mob {R}
//! Instant
//!
//! Strive — This spell costs {2}{R} more to cast for each target beyond the first.
//! Any number of target creatures each get +2/+0 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread e5e72eb85593, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RouseTheMob
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{R}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
