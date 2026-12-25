// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryotheory Adept {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {3}{U}, Exile this card from your graveyard: Tap target creature and put a stun counter on it.
//! Activate only as a sorcery. (If a permanent with a stun counter would become untapped, remove
//! one from it instead.)
// End of the generated card header.
// Provisional (unread 5d7f848bb6a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryotheoryAdept
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::of(
            mana("{3}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
