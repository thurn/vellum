// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Witch {3}{B}
//! Creature — Human Shaman, 4/2
//!
//! Spells your opponents cast that target this creature cost {1} less to cast.
//! When this creature dies, return it to the battlefield transformed under your control attached to
//! target opponent.
//!
//! Infectious Curse
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Spells you cast that target enchanted player cost {1} less to cast.
//! At the beginning of enchanted player's upkeep, that player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells [...] that target enchanted player".
const TARGETS_ENCHANTED_PLAYER: Filter = Filter::Targets {
    what: &Recipients::Players(Players::Enchanted),
    only: false,
};

pub static CARD: CardDef = card_with_shape(
    Card::AccursedWitch,
    PrintedShape::AccursedWitch,
    &[
        Printed::AccursedWitch.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::EachOpponent,
                targets_this(),
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::DIES)
                .target(&TargetSpec::opponent())
                .effect(&return_transformed_attached(
                    that_card_from_your_graveyard(),
                    you(),
                    Recipients::Players(target_player()),
                )),
        ]),
        Printed::InfectiousCurse.abilities(&[
            Ability::spell().target(&TargetSpec::player()),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                TARGETS_ENCHANTED_PLAYER,
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
                &sequence(&[lose_life(that_player(), 1), gain_life(you(), 1)]),
            ),
        ]),
    ],
);
