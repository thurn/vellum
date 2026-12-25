// Generated from the card store by `just card header`: notes go below the end marker.
//! Harness by Force {1}{R}{R}
//! Sorcery
//!
//! Strive — This spell costs {2}{R} more to cast for each target beyond the first.
//! Gain control of any number of target creatures until end of turn. Untap those creatures. They
//! gain haste until end of turn.
// End of the generated card header.
// Provisional (unread bb998269f48e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarnessByForce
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
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
