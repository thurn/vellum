// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowl, Stoic Strategist {3}{W}
//! Legendary Artifact Creature — Robot, 3/3
//!
//! More Than Meets the Eye {2}{W} (You may cast this card converted for {2}{W}.)
//! Whenever Prowl attacks, exile up to one other target tapped creature or Vehicle. For as long as
//! that card remains exiled, its owner may play it.
//! Whenever a player plays a card exiled with Prowl, you draw a card and convert Prowl.
//!
//! Prowl, Pursuit Vehicle
//! Legendary Artifact — Vehicle, 2/3
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Whenever another creature or Vehicle you control enters, put a +1/+1 counter on Prowl. If this
//! is the second time this ability has resolved this turn, convert Prowl.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, Subject};

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{2}{W}"))];
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));

const CREATURE_OR_VEHICLE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Vehicle),
]);

pub static CARD: CardDef = card_with_shape(
    Card::ProwlStoicStrategist,
    PrintedShape::ProwlStoicStrategist,
    &[
        Printed::ProwlStoicStrategist
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                whenever_attacks(&sequence(&[
                    exile_linked(target()),
                    permit_cast(
                        owner_of(those()),
                        those(),
                        Duration::Indefinite,
                        CastTerms::PLAIN.played(),
                    ),
                ]))
                .target(
                    &TargetSpec::up_to_one(
                        TargetKind::Permanent,
                        Filter::All(&[Filter::Tapped, CREATURE_OR_VEHICLE]),
                    )
                    .other(),
                ),
                Ability::triggered(
                    &Trigger::of(TriggerEvent::PlaysExiledWithThis, Subject::A(Filter::Any))
                        .whose(Players::EachPlayer),
                )
                .effect(&sequence(&[draw(you(), 1), CONVERT])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::And]).says_you()]),
        Printed::ProwlPursuitVehicle
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Enters,
                    Subject::Another(Filter::All(&[
                        CREATURE_OR_VEHICLE,
                        Filter::Whose(&Players::You),
                    ])),
                ))
                .effect(&sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    if_then(
                        Condition::Compare(
                            Amount::TimesResolvedThisTurn,
                            Comparison::Equal,
                            Amount::Fixed(2),
                        ),
                        &CONVERT,
                    ),
                ])),
            ]),
    ],
);
