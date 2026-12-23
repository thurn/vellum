// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimecia, Time Sorceress {3}{U}{B}
//! Legendary Creature — Human Warlock, 4/5
//!
//! Whenever Ultimecia enters or attacks, surveil 2. (Look at the top two cards of your library,
//! then put any number of them into your graveyard and the rest on top of your library in any
//! order.)
//! At the beginning of your end step, you may pay {4}{U}{U}{B}{B} and exile eight cards from your
//! graveyard. If you do, transform Ultimecia.
//!
//! Ultimecia, Omnipotent
//! Legendary Creature — Nightmare Warlock, 7/7
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Time Compression — When this creature transforms into Ultimecia, Omnipotent, take an extra turn
//! after this one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::UltimeciaTimeSorceress,
    PrintedShape::UltimeciaTimeSorceress,
    &[
        Printed::UltimeciaTimeSorceress.abilities(&[
            when_enters(&surveil(you(), 2)),
            whenever_attacks(&surveil(you(), 2)).in_paragraph_before(),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        mana("{4}{U}{U}{B}{B}"),
                        &[CostPart::exile(8, Zone::Graveyard, Filter::Any)],
                    ),
                ),
                if_then(if_you_do(), &transform(this())),
            ])),
        ]),
        Printed::UltimeciaOmnipotent
            .keywords(Keywords::MENACE)
            .flavor_words(&[FlavorWord::new(0, "Time Compression")])
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .effect(&extra_turn(you()))]),
    ],
);
