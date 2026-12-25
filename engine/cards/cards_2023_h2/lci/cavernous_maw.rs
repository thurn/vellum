// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavernous Maw
//! Land — Cave
//!
//! {T}: Add {C}.
//! {2}: This land becomes a 3/3 Elemental creature until end of turn. It's still a Cave land.
//! Activate only if the number of other Caves you control plus the number of Cave cards in your
//! graveyard is three or greater.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CAVES: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Cave),
    yours(),
])));

const CAVE_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Subtype(Subtype::Cave),
);

const THREE_CAVES: Condition = Condition::Compare(
    Amount::Sum(&Amount::Count(&OTHER_CAVES), &Amount::Count(&CAVE_CARDS)),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::CavernousMaw
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{2}")))
            .only_if(&THREE_CAVES)
            .effect(&modify(
                this(),
                &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
