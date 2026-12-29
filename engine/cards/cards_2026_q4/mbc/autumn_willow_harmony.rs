// Generated from the card store by `just card header`: notes go below the end marker.
//! Autumn Willow, Harmony {3}{G}{G}
//! Legendary Creature — Avatar, 3/3
//!
//! Hexproof
//! When Autumn Willow enters, create a 1/1 green Forest Dryad land creature token. (It's affected
//! by summoning sickness.)
//! Whenever you tap a land creature for mana, add an additional {G}.
// End of the generated card header.
// Provisional (unread f4b214241401, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Autumn Willow, Harmony
static FOREST_DRYAD: CardDef = Token::ForestDryadToken.card();

pub static CARD: CardDef = Printed::AutumnWillowHarmony
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        when_enters(&create_tokens(you(), &FOREST_DRYAD, 1)),
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Types(Types::CREATURE),
            ])),
            Added::Of(ManaSet::one(ManaColor::Green)),
        )),
    ])
    .card()
    .creating(&[&FOREST_DRYAD]);
