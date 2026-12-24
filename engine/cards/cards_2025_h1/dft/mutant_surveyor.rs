// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutant Surveyor {2}{B}
//! Creature — Mutant Scout, 2/3
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {2}: This creature gets +1/+1 until end of turn.
//! Max speed — {3}, Exile this card from your graveyard: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutantSurveyor
    .abilities(&[
        Ability::start_your_engines(),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::max_speed(
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::This(CostAction::Exile)]))
                .in_graveyard()
                .effect(&draw(you(), 1)),
        ),
    ])
    .card();
