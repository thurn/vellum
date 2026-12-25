// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Banditry {X}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, it deals X damage to each creature.
//! Whenever one or more creatures your opponents control die, you create a Treasure token. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 434091c8a583, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::SpitefulBanditry
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::X,
        }),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).says_you(),
    ])
    .card()
    .creating(&[&TREASURE]);
