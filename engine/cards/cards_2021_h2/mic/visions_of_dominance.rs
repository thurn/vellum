// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Dominance {2}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on it.
//! Flashback {8}{G}{G}. This spell costs {X} less to cast this way, where X is the greatest mana
//! value of a commander you own on the battlefield or in the command zone. (You may cast this card
//! from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "X, where X is the greatest mana value of a commander you own on the battlefield or in the command
/// zone".
const COMMANDER_MV: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::VisionsOfDominance
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                double_counters(target(), CounterKind::PlusOne),
            ])),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessByForKind(CastingKind::Flashback, &COMMANDER_MV),
        ))
        .on_the_stack(),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{G}{G}"),
        parts: &[],
    }])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
