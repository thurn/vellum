// Generated from the card store by `just card header`: notes go below the end marker.
//! Twining Twins {2}{U}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flying, vigilance, ward {1}
//!
//! Swift Spiral {1}{W}
//! Instant — Adventure
//!
//! Exile target nontoken creature. Return it to the battlefield under its owner's control at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwiningTwins,
    PrintedShape::TwiningTwins,
    &[
        Printed::TwiningTwins
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::ward(Cost::mana(mana("{1}")))]),
        Printed::SwiftSpiral.abilities(&[
            Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                ))
                .effect(&sequence(&[exile(target()), delay_with(1, those())])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&return_to_battlefield(carried_object())),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
