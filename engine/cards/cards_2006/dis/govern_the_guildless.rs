// Generated from the card store by `just card header`: notes go below the end marker.
//! Govern the Guildless {5}{U}
//! Sorcery
//!
//! Gain control of target monocolored creature.
//! Forecast — {1}{U}, Reveal this card from your hand: Target creature becomes the color or colors
//! of your choice until end of turn. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GovernTheGuildless
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::ColorCount(1)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
        Ability::forecast(
            mana("{1}{U}"),
            &TargetSpec::creature(),
            &sequence(&[
                Effect::Choice(ChoiceEffect::ChooseColors),
                modify(
                    target(),
                    &[Modification::Chosen {
                        kind: ChosenKind::Color,
                        set: true,
                    }],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
