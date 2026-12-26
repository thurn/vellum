// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo, Birthday Celebrant {W}{B}{G}
//! Legendary Creature — Halfling Rogue, 2/3
//!
//! If you would gain life, you gain that much life plus 1 instead.
//! {2}{W}{B}{G}, {T}, Exile Bilbo: Search your library for any number of creature cards, put them
//! onto the battlefield, then shuffle. Activate only if you have 111 or more life.
// End of the generated card header.
// Provisional (unread 91f985429c01, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BilboBirthdayCelebrant
    .abilities(&[
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
        Ability::activated(Cost::of(
            mana("{2}{W}{B}{G}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(111),
        ))
        .effect(&Effect::Search {
            player: Players::You,
            filter: Filter::Types(Types::CREATURE),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefield,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
