// Generated from the card store by `just card header`: notes go below the end marker.
//! Seven of Nine, Unassimilated {1}{U}
//! Legendary Artifact Creature — Human Officer, 0/4
//!
//! At the beginning of your first main phase, draw a card. Then discard a card unless you control
//! five or more differently named lands.
//! {6}{U}: Seven of Nine's base power and toughness become 7/9. Activate only if you control seven
//! or more differently named lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SevenOfNineUnassimilated
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                draw(you(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Distinct(
                            Quality::Name,
                            &permanents(Filter::All(&[
                                Filter::Types(Types::LAND),
                                Filter::Whose(&Players::You),
                            ])),
                        ),
                        Comparison::LessThan,
                        Amount::Fixed(5),
                    ),
                    &discard(you(), 1),
                ),
            ]),
        ),
        Ability::activated(Cost::mana(mana("{6}{U}")))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(7),
                    &Amount::Fixed(9),
                )],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
