// Generated from the card store by `just card header`: notes go below the end marker.
//! Caldaia Guardian {3}{G}
//! Creature — Human Soldier, 4/3
//!
//! Whenever this creature or another creature you control with mana value 4 or greater dies, create
//! two 1/1 green and white Citizen creature tokens.
//! Blitz {2}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread 8d4039c263b0, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Caldaia Guardian
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        mana_value_at_least(4),
    ])),
);
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::CaldaiaGuardian
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &CITIZEN, 2)),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&CITIZEN]);
