// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Coppercoats {2}{W}
//! Instant
//!
//! Strive — This spell costs {1}{W} more to cast for each target beyond the first.
//! Choose any number of target opponents. Create X 1/1 white Human Soldier creature tokens, where X
//! is the number of creatures those opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Call the Coppercoats
static SOLDIER: CardDef = Token::HumanSoldierToken.card();

/// "The number of creatures those opponents control". With no targets it is zero.
static THEIR_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &target_player(),
    filter: creature(),
});

pub static CARD: CardDef = Printed::CallTheCoppercoats
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}{W}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::opponent().range(0, u8::MAX))
            .effect(&create_tokens_arriving(
                you(),
                &SOLDIER,
                THEIR_CREATURES,
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&SOLDIER]);
