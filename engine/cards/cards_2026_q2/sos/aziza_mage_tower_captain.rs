// Generated from the card store by `just card header`: notes go below the end marker.
//! Aziza, Mage Tower Captain {R}{W}
//! Legendary Creature — Djinn Sorcerer, 2/2
//!
//! Whenever you cast an instant or sorcery spell, you may tap three untapped creatures you control.
//! If you do, copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread 71b2efd916c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AzizaMageTowerCaptain
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::Chosen(
                            CostAction::Tap,
                            Chosen {
                                zone: Zone::Battlefield,
                                filter: Filter::All(&[
                                    Filter::Types(Types::CREATURE),
                                    Filter::Whose(&Players::You),
                                ]),
                                other: false,
                                measure: Measure::Count(3),
                            },
                        )],
                    ),
                ),
                if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
            ],
        )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
