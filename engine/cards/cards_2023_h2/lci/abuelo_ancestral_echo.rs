// Generated from the card store by `just card header`: notes go below the end marker.
//! Abuelo, Ancestral Echo {1}{W}{U}
//! Legendary Creature — Spirit, 2/2
//!
//! Flying, ward {2}
//! {1}{W}{U}: Exile another target creature or artifact you control. Return it to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbueloAncestralEcho
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::mana(mana("{1}{W}{U}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
