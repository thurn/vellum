// Generated from the card store by `just card header`: notes go below the end marker.
//! Mimeofacture {3}{U}
//! Sorcery
//!
//! Replicate {3}{U} (When you cast this spell, copy it for each time you paid its replicate cost.
//! You may choose new targets for the copies.)
//! Choose target permanent an opponent controls. Search that player's library for a card with the
//! same name and put it onto the battlefield under your control. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const THAT_PLAYER: Players = controller_of(THAT);

static FOUND: PutOnto = onto_battlefield_under(those(), Players::You);

pub static CARD: CardDef = Printed::Mimeofacture
    .casting(&[CastingOption::Replicate {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Whose(
                &Players::EachOpponent,
            )))
            .effect(&sequence(&[
                Effect::SearchZones {
                    searcher: you(),
                    owner: &THAT_PLAYER,
                    zones: &[Zone::Library],
                    filter: Filter::SameNameAs(&THAT),
                    count: Amount::Fixed(1),
                    found: Found::KeepWithoutShuffle,
                    either: false,
                },
                put_onto_battlefield(&FOUND),
                shuffle(THAT_PLAYER),
            ])),
    ])
    .card();
