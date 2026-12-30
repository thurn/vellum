// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanwell, Avenger Ace {1}{W}
//! Legendary Creature — Human Pilot, 3/1
//!
//! As long as an artifact creature you control is attacking, prevent all damage that would be dealt
//! to Sanwell.
//! Whenever Sanwell becomes tapped, exile the top six cards of your library. You may cast a Vehicle
//! or artifact creature spell from among them. Then put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_ATTACKING_ARTIFACT_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
    yours(),
    Filter::Attacking,
]));

static PREVENT_ALL: Replacement = Replacement {
    replaces: vellum_card::Replaced::Damage(&DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Permanents(Objects::This)),
        combat: None,
    }),
    rewrite: vellum_card::Rewrite::PreventAll,
};

/// "A Vehicle or artifact creature spell."
static VEHICLE_OR_ARTIFACT_CREATURE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Vehicle),
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
]);

pub static CARD: CardDef = Printed::SanwellAvengerAce
    .abilities(&[
        Ability::replacing(&PREVENT_ALL).only_if(&Condition::Compare(
            Amount::Count(&YOUR_ATTACKING_ARTIFACT_CREATURES),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            exile(top_of_library(&you(), 6)),
            may_cast_on(
                you(),
                Objects::ExiledThisWay,
                &const { CastTerms::PLAIN.spells(&VEHICLE_OR_ARTIFACT_CREATURE) },
            ),
            put_into_library(Objects::ExiledThisWay, LibraryPosition::BottomRandom),
        ])),
    ])
    .card();
