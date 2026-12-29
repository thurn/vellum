// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrasios, Triton Hero {G}{U}
//! Legendary Creature — Merfolk Wizard, 1/3
//!
//! {4}: Scry 1, then reveal the top card of your library. If it's a land card, put it onto the
//! battlefield tapped. Otherwise, draw a card.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ThrasiosTritonHero
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}"))).effect(&sequence(&[
            scry(you(), 1),
            reveal(top_of_library(&you(), 1)),
            if_else(
                Condition::Is(those(), Filter::Types(Types::LAND)),
                &put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
                &draw(you(), 1),
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
