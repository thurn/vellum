// Generated from the card store by `just card header`: notes go below the end marker.
//! Dancing from Dark to Dawn {3}{G}{G}
//! Enchantment
//!
//! Whenever you cast a creature spell, put X +1/+1 counters on target creature you control, where X
//! is that spell's mana value.
//! Landfall — Whenever a land you control enters, create a 2/2 green Bear creature token.
// End of the generated card header.
// Provisional (unread 5809ee5dd13b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dancing from Dark to Dawn
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::DancingFromDarkToDawn
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::ManaValue(Objects::TriggeredOn),
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &BEAR, 1)),
    ])
    .card()
    .creating(&[&BEAR]);
