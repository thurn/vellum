// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul, the Promised End {13}
//! Legendary Creature — Eldrazi, 13/13
//!
//! This spell costs {1} less to cast for each card type among cards in your graveyard.
//! When you cast this spell, you gain control of target opponent during that player's next turn.
//! After that turn, that player takes an extra turn.
//! Flying, trample, protection from instants
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Protection from instants."
static PROTECTION: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::AddProtection(Protection::From(
        &Filter::Types(Types::INSTANT),
    ))],
};

pub static CARD: CardDef = Printed::EmrakulThePromisedEnd
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Distinct(
                Quality::CardType,
                &graveyard_of(&Players::You),
            )),
        ))
        .on_the_stack(),
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::opponent())
            .effect(&control_player_then_extra_turn(target_player())),
        Ability::static_ability(&PROTECTION),
    ])
    .card();
