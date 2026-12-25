// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Heroics {2}{G}
//! Instant
//!
//! Strive — This spell costs {1}{G} more to cast for each target beyond the first.
//! Any number of target creatures each get +2/+2 until end of turn. Untap those creatures.
// End of the generated card header.
// Provisional (unread fdcc4b3c0b42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalHeroics
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}{G}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
