// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall Off {3}{W}
//! Instant
//!
//! This spell costs {1} less to cast for each creature your opponents control.
//! Create a 0/4 colorless Wall creature token with defender. You gain 4 life.
// End of the generated card header.
// Provisional (unread 322897462fc6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wall Off
static WALL: CardDef = Token::WallTokenC04.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::WallOff
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))),
        ))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &WALL, 1),
            gain_life(you(), 4),
        ])),
    ])
    .card()
    .creating(&[&WALL]);
