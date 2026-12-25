// Generated from the card store by `just card header`: notes go below the end marker.
//! Kefnet's Monument {3}
//! Legendary Artifact
//!
//! Blue creature spells you cast cost {1} less to cast.
//! Whenever you cast a creature spell, target creature an opponent controls doesn't untap during
//! its controller's next untap step.
// End of the generated card header.
// Provisional (unread 430d8e1a7d9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KefnetsMonument
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&skip_next_untap(target())),
    ])
    .card();
