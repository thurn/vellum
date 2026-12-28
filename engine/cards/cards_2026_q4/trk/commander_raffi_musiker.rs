// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Raffi Musiker {2}{B}
//! Legendary Creature — Human Officer, 3/2
//!
//! When Commander Musiker enters, choose one —
//! • Exile up to one target card from a graveyard. You gain 2 life.
//! • Investigate. You lose 2 life. (Create a Clue token. It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::CommanderRaffiMusiker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[exile(target()), gain_life(you(), 2)]),
                &[TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::Any,
                )],
            ),
            Mode::new(&sequence(&[investigate(), lose_life(you(), 2)]), &[]),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[2])
        .joined(&[Join::Stop, Join::Stop])])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
