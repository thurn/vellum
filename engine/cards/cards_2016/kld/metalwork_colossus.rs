// Generated from the card store by `just card header`: notes go below the end marker.
//! Metalwork Colossus {11}
//! Artifact Creature — Construct, 10/10
//!
//! This spell costs {X} less to cast, where X is the total mana value of noncreature artifacts you
//! control.
//! Sacrifice two artifacts: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 61906a184258, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetalworkColossus
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::ManaValue(permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ])))),
        ))
        .on_the_stack()
        .where_x(),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Types(Types::ARTIFACT),
            2,
        )]))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
