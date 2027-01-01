// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Encounter {G}{G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may exile a creature card from among them. Put
//! the rest on the bottom of your library in a random order. You may cast the exiled card this
//! turn. At the beginning of the next combat phase this turn, target creature you control deals
//! damage equal to its power to up to one target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_A_CREATURE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::FeralEncounter
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            dig(
                you(),
                5,
                Taken::Choose(&EXILE_A_CREATURE),
                LibraryOrder::Random,
            ),
            permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
            delay(1),
        ])),
        Ability::triggered(
            &Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer).next_this_turn(),
        )
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        })),
    ])
    .card();
