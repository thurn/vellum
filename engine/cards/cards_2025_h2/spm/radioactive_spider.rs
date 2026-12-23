// Generated from the card store by `just card header`: notes go below the end marker.
//! Radioactive Spider {G}
//! Creature — Spider, 1/1
//!
//! Reach, deathtouch
//! Fateful Bite — {2}, Sacrifice this creature: Search your library for a Spider Hero card, reveal
//! it, put it into your hand, then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadioactiveSpider
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&search(
                you(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Hero),
                    Filter::Subtype(Subtype::Spider),
                ]),
                Found::RevealToHand,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Fateful Bite")])
    .card();
