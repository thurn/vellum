// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Idol Trap {5}{R}
//! Instant — Trap
//!
//! This spell costs {1} less to cast for each attacking creature.
//! Create a 6/12 colorless Construct artifact creature token with trample. Exile it at the
//! beginning of your next end step.
// End of the generated card header.
// Provisional (unread 926e598a2d29, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stone Idol Trap
static CONSTRUCT: CardDef = Token::ConstructToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::StoneIdolTrap
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])))),
        ))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &CONSTRUCT, 1),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&exile(carried_object())),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
