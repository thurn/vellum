// Generated from the card store by `just card header`: notes go below the end marker.
//! Minion of the Mighty {R}
//! Creature — Kobold, 0/1
//!
//! Menace
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, you may put a Dragon creature card from your hand onto the battlefield
//! tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_CREATURE: Filter = Filter::All(&[creature(), Filter::Subtype(Subtype::Dragon)]);

pub static CARD: CardDef = Printed::MinionOfTheMighty
    .keywords(Keywords::MENACE)
    .abilities(&[pack_tactics(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), DRAGON_CREATURE),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: true,
            linked: false,
            attacking: Arrival::attacking(Players::EachOpponent).attacking,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();
