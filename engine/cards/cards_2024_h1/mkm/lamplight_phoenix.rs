// Generated from the card store by `just card header`: notes go below the end marker.
//! Lamplight Phoenix {1}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying
//! When this creature dies, you may exile it and collect evidence 4. If you do, return this card to
//! the battlefield tapped. (To collect evidence 4, exile cards with total mana value 4 or greater
//! from your graveyard.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LamplightPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::ExileAndCollectEvidence {
            card: Objects::TriggeredOnIn(Zone::Graveyard),
            n: 4,
        }),
        if_then(
            Condition::Did,
            &put_onto_battlefield(&PutOnto {
                objects: those(),
                under: Some(Players::You),
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ]))])
    .card();
