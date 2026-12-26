// Generated from the card store by `just card header`: notes go below the end marker.
//! Ilharg, the Raze-Boar {3}{R}{R}
//! Legendary Creature — Boar God, 6/6
//!
//! Trample
//! Whenever Ilharg attacks, you may put a creature card from your hand onto the battlefield tapped
//! and attacking. Return that creature to your hand at the beginning of the next end step.
//! When Ilharg dies or is put into exile from the battlefield, you may put it into its owner's
//! library third from the top.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, Objects, PutOnto};

pub static CARD: CardDef = Printed::IlhargTheRazeBoar
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    ..onto_battlefield(those())
                }),
            ]),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrExiled,
            vellum_card::Subject::This,
        ))
        .effect(&may(
            you(),
            &put_into_library(that_card_where_it_went(), LibraryPosition::FromTop(3)),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(Objects::Carried)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
