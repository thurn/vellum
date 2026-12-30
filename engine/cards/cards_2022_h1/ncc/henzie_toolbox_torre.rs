// Generated from the card store by `just card header`: notes go below the end marker.
//! Henzie "Toolbox" Torre {B}{R}{G}
//! Legendary Creature — Devil Rogue, 3/3
//!
//! Each creature spell you cast with mana value 4 or greater has blitz. The blitz cost is equal to
//! its mana cost. (You may choose to cast that spell for its blitz cost. If you do, it gains haste
//! and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
//! Blitz costs you pay cost {1} less for each time you've cast your commander from the command zone
//! this game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HenzieToolboxTorre
    .abilities(&[
        Ability::rule_change(&RuleChange::spells_have_blitz(Filter::All(&[
            Filter::Types(Types::CREATURE),
            mana_value_at_least(4),
        ]))),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessByForKind(CastingKind::Blitz, &Amount::CommanderCasts(Players::You)),
        )),
    ])
    .grants(&[Ability::GIVEN_BLITZ_DRAW])
    .card();
