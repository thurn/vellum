// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of Dusan {2}{G}
//! Creature — Human Warrior, 4/2
//!
//! Trample
//! Renew — {1}{G}, Exile this card from your graveyard: Put a +1/+1 counter and a trample counter
//! on target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfDusan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            add_counters(target(), CounterKind::Trample, 1),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Renew")])
    .card();
