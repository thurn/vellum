// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien, Nature's Avenger {4}{G}{G}
//! Legendary Planeswalker — Vivien, loyalty 3
//!
//! +1: Put three +1/+1 counters on up to one target creature.
//! −1: Reveal cards from the top of your library until you reveal a creature card. Put that card
//! into your hand and the rest on the bottom of your library in a random order.
//! −6: Target creature gets +10/+10 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread c15fe5684871, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivienNaturesAvenger
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3)),
        Ability::activated(Cost::loyalty(-1)).effect(&reveal_until_then(
            you(),
            Filter::Types(Types::CREATURE),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(10, 10),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
