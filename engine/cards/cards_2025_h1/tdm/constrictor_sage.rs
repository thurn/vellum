// Generated from the card store by `just card header`: notes go below the end marker.
//! Constrictor Sage {4}{U}
//! Creature — Snake Wizard, 4/4
//!
//! When this creature enters, tap target creature an opponent controls and put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Renew — {2}{U}, Exile this card from your graveyard: Tap target creature an opponent controls
//! and put a stun counter on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPOSING: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
);
const STUN: Effect = sequence(&[
    Effect::Tap(target()),
    add_counters(target(), CounterKind::Stun, 1),
]);

pub static CARD: CardDef = Printed::ConstrictorSage
    .abilities(&[
        when_enters(&STUN).target(&OPPOSING),
        Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&OPPOSING)
        .effect(&STUN),
    ])
    .flavor_words(&[FlavorWord::new(1, "Renew")])
    .card();
