// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner Demons Gangsters {3}{B}
//! Creature — Human Rogue Villain, 3/4
//!
//! Discard a card: This creature gets +1/+0 and gains menace until end of turn. Activate only as a
//! sorcery. (It can't be blocked except by two or more creatures.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnerDemonsGangsters
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .as_a_sorcery()
            .effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
