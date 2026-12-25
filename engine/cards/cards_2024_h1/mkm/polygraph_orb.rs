// Generated from the card store by `just card header`: notes go below the end marker.
//! Polygraph Orb {4}{B}
//! Artifact
//!
//! When this artifact enters, look at the top four cards of your library. Put two of them into your
//! hand and the rest into your graveyard. You lose 2 life.
//! {2}, {T}, Collect evidence 3: Each opponent loses 3 life unless they discard a card or sacrifice
//! a creature. (To collect evidence 3, exile cards with total mana value 3 or greater from your
//! graveyard.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(creature())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&DISCARD), Cost::of_parts(&SACRIFICE)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::PolygraphOrb
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(4),
                take: taken_into_hand(2),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            },
            lose_life(you(), 2),
        ])),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::collect_evidence(3)],
        ))
        .effect(&for_each_player(
            each_opponent(),
            &unless(
                &lose_life(that_player(), 3),
                that_player(),
                Cost::of_parts(&EITHER_PART),
            ),
        )),
    ])
    .card();
