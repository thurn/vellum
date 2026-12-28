// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirefly Hive {3}
//! Artifact
//!
//! {3}, {T}: Flip a coin. If you win the flip, create a 2/2 colorless Insect artifact creature
//! token with flying named Wirefly. If you lose the flip, destroy all permanents named Wirefly.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WIREFLY: CardDef = unprinted_token(
    "Wirefly",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Insect]),
    Colors::NONE,
    Some((2, 2)),
)
.keywords(Keywords::FLYING)
.card();

pub static CARD: CardDef = Printed::WireflyHive
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            flip_coin(you()),
            if_else(
                if_you_win_the_flip(),
                &create_tokens(you(), &WIREFLY, 1),
                &destroy(permanents(Filter::Named("Wirefly"))),
            ),
        ])),
    ])
    .card()
    .creating(&[&WIREFLY]);
