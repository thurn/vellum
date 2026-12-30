// Generated from the card store by `just card header`: notes go below the end marker.
//! Ratchet, Field Medic {2}{W}
//! Legendary Artifact Creature — Robot, 2/4
//!
//! More Than Meets the Eye {1}{W} (You may cast this card converted for {1}{W}.)
//! Lifelink
//! Whenever you gain life, you may convert Ratchet. When you do, return target artifact card with
//! mana value less than or equal to the amount of life you gained this turn from your graveyard to
//! the battlefield tapped.
//!
//! Ratchet, Rescue Racer
//! Legendary Artifact — Vehicle, 1/4
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Lifelink
//! Whenever one or more nontoken artifacts you control are put into a graveyard from the
//! battlefield, convert Ratchet. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, PutOnto, Subject};

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{1}{W}"))];
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));

const NONTOKEN_ARTIFACTS_DIE: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Not(&Filter::Token),
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = card_with_shape(
    Card::RatchetFieldMedic,
    PrintedShape::RatchetFieldMedic,
    &[
        Printed::RatchetFieldMedic
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::LIFELINK)
            .abilities(&[
                Ability::triggered(&const { Trigger::gains_life(Players::You) }).effect(&sequence(
                    &[may(you(), &CONVERT), reflexive(Condition::Did, 1)],
                )),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(&TargetSpec::graveyard_card(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::AtMost,
                            StatValue::Amount(&Amount::Tally(
                                Players::You,
                                Tally::LifeGained,
                                Span::ThisTurn,
                            )),
                        ),
                    ])))
                    .effect(&put_onto_battlefield(&PutOnto {
                        objects: target(),
                        under: None,
                        tapped: true,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    })),
            ]),
        Printed::RatchetRescueRacer
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::LIFELINK)
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&NONTOKEN_ARTIFACTS_DIE)
                    .triggers_once_each_turn()
                    .effect(&CONVERT),
            ]),
    ],
);
