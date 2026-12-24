// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapyard Recombiner {3}
//! Artifact Creature — Construct, 0/0
//!
//! Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
//! {T}, Sacrifice an artifact: Search your library for a Construct card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (unread d224f935fe17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapyardRecombiner
    .abilities(&[
        Ability::modular(2),
        Ability::modular_dies(),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]))
        .effect(&search(
            you(),
            Filter::Subtype(Subtype::Construct),
            Found::RevealToHand,
        )),
    ])
    .card();
