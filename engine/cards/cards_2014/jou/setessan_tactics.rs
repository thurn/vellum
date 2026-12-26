// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Tactics {1}{G}
//! Instant
//!
//! Strive — This spell costs {G} more to cast for each target beyond the first.
//! Until end of turn, any number of target creatures each get +1/+1 and gain "{T}: This creature
//! fights another target creature."
// End of the generated card header.
// Provisional (unread 623b366ca698, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetessanTactics
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{G}")),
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
                &[Modification::ModifyPt(1, 1), Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&fight(this(), target()))])
    .card();
