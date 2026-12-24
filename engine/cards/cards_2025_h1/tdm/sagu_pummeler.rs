// Generated from the card store by `just card header`: notes go below the end marker.
//! Sagu Pummeler {3}{G}
//! Creature — Beast, 4/4
//!
//! Reach
//! Renew — {4}{G}, Exile this card from your graveyard: Put two +1/+1 counters and a reach counter
//! on target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaguPummeler
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{4}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            add_counters(target(), CounterKind::Reach, 1),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Renew")])
    .card();
