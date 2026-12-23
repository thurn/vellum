// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, King of Figaro {4}{U}{U}
//! Legendary Creature — Human Artificer Noble, 4/5
//!
//! When Edgar enters, draw a card for each artifact you control.
//! Two-Headed Coin — The first time you flip one or more coins each turn, those coins come up heads
//! and you win those flips.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgarKingOfFigaro
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::replacing(&Replacement::wins_flips(Players::You).first_each_turn()),
    ])
    .flavor_words(&[FlavorWord::new(1, "Two-Headed Coin")])
    .card();
