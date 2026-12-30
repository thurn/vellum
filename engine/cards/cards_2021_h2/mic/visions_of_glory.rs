// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Glory {4}{W}
//! Sorcery
//!
//! Create a 1/1 white Human creature token for each creature you control.
//! Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is the greatest mana
//! value of a commander you own on the battlefield or in the command zone. (You may cast this card
//! from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Visions of Glory
static HUMAN: CardDef = Token::HumanTokenW.card();

/// "X, where X is the greatest mana value of a commander you own on the battlefield or in the command
/// zone".
const COMMANDER_MV: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::VisionsOfGlory
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &HUMAN,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessByForKind(CastingKind::Flashback, &COMMANDER_MV),
        ))
        .on_the_stack(),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{8}{W}{W}"),
        parts: &[],
    }])
    .card()
    .creating(&[&HUMAN]);
