// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Kotis {1}{U}
//! Creature — Human Rogue, 2/1
//!
//! Renew — {3}{U}, Exile this card from your graveyard: Put two +1/+1 counters on target creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfKotis
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Renew")])
    .card();
