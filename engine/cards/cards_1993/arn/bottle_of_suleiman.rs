// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottle of Suleiman {4}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Flip a coin. If you win the flip, create a 5/5 colorless Djinn
//! artifact creature token with flying. If you lose the flip, this artifact deals 5 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DJINN: CardDef = unprinted_token(
    "Djinn Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Djinn]),
    Colors::NONE,
    Some((5, 5)),
)
.keywords(Keywords::FLYING)
.card();

pub static CARD: CardDef = Printed::BottleOfSuleiman
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            flip_coin(you()),
            if_else(
                if_you_win_the_flip(),
                &create_tokens(you(), &DJINN, 1),
                &deal_damage_to(you(), 5),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&DJINN]);
