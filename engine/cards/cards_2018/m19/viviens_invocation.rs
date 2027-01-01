// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Invocation {5}{G}{G}
//! Sorcery
//!
//! Look at the top seven cards of your library. You may put a creature card from among them onto
//! the battlefield. Put the rest on the bottom of your library in a random order. When a creature
//! is put onto the battlefield this way, it deals damage equal to its power to target creature an
//! opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature that did get onto the battlefield. A card that couldn't enter is still among
/// those picked.
const ARRIVED: Filter = Filter::All(&[creature(), Filter::InZone(Zone::Battlefield)]);

pub static CARD: CardDef = Printed::ViviensInvocation
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            dig_choose(
                you(),
                7,
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: Filter::Types(Types::CREATURE),
                    to: PutTo::Battlefield { tapped: false },
                    different: None,
                },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
            reflexive_carrying_objects(Condition::Is(Objects::Those, ARRIVED), 1, &those()),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: Objects::Carried,
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(Objects::Carried),
            })),
    ])
    .card();
