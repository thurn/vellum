// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Duplicity {2}{U}
//! Sorcery
//!
//! Exchange control of two target creatures you don't control.
//! Flashback {8}{U}{U}. This spell costs {X} less to cast this way, where X is the greatest mana
//! value of a commander you own on the battlefield or in the command zone. (You may cast this card
//! from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Creature you don't control".
const NOT_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

/// "X, where X is the greatest mana value of a commander you own on the battlefield or in the command
/// zone".
const COMMANDER_MV: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::VisionsOfDuplicity
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, NOT_YOURS))
            .effect(&exchange_control(target(), target())),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessByForKind(CastingKind::Flashback, &COMMANDER_MV),
        ))
        .on_the_stack(),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{U}{U}"),
        parts: &[],
    }])
    .card();
