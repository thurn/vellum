// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of the Wakening Sun {W}
//! Creature — Human Cleric, 1/1
//!
//! At the beginning of your upkeep, you may reveal a Dinosaur card from your hand. If you do, you
//! gain 2 life.
//! {3}{W}{W}, Sacrifice this creature: Search your library for a Dinosaur card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may reveal a Dinosaur card from your hand. If you do, you gain 2 life."
const REVEAL: Effect = sequence(&[
    may_choose_hidden(
        you(),
        cards_in(
            Zone::Hand,
            &Players::You,
            Filter::Subtype(Subtype::Dinosaur),
        ),
        Prompt::new(Purpose::Choose).most(1),
    ),
    reveal(those()),
    if_then(if_you_do(), &gain_life(you(), 2)),
]);

pub static CARD: CardDef = Printed::PriestOfTheWakeningSun
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&REVEAL),
        Ability::activated(Cost::of(mana("{3}{W}{W}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::Subtype(Subtype::Dinosaur),
            Found::RevealToHand,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
