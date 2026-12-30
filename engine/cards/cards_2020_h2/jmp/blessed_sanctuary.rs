// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Sanctuary {3}{W}{W}
//! Enchantment
//!
//! Prevent all noncombat damage that would be dealt to you and creatures you control.
//! Whenever a nontoken creature you control enters, create a 2/2 white Unicorn creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const NONTOKEN_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);
static UNICORN: CardDef = unprinted_token(
    "Unicorn Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Unicorn]),
    Colors::WHITE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::BlessedSanctuary
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Both(
                    Players::You,
                    permanents(creature_you_control()),
                )),
                combat: Some(false),
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::triggered(&NONTOKEN_CREATURE_ENTERS).effect(&create_tokens(you(), &UNICORN, 1)),
    ])
    .card()
    .creating(&[&UNICORN]);
