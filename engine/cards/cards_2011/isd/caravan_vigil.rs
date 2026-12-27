// Generated from the card store by `just card header`: notes go below the end marker.
//! Caravan Vigil {G}
//! Sorcery
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! Morbid — You may put that card onto the battlefield instead of putting it into your hand if a
//! creature died this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE_DIED: Condition = Condition::Compare(
    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::CaravanVigil
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::MayEnterInsteadOfHandIf(&A_CREATURE_DIED),
    ))])
    .flavor_words(&[FlavorWord::last(0, "Morbid")])
    .card();
