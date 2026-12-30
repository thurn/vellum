// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Ruin {3}{R}
//! Sorcery
//!
//! Each opponent sacrifices an artifact. For each artifact sacrificed this way, you create a
//! Treasure token.
//! Flashback {8}{R}{R}. This spell costs {X} less to cast this way, where X is the greatest mana
//! value of a commander you own on the battlefield or in the command zone. (You may cast this card
//! from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "X, where X is the greatest mana value of a commander you own on the battlefield or in the command
/// zone".
const COMMANDER_MV: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::VisionsOfRuin
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            sacrifice_chosen(each_opponent(), Filter::Types(Types::ARTIFACT), 1),
            create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Count(&Objects::Sacrificed),
                Arrival::NONE,
            ),
        ])),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessByForKind(CastingKind::Flashback, &COMMANDER_MV),
        ))
        .on_the_stack(),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{R}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&TREASURE]);
