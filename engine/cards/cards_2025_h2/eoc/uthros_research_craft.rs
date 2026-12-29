// Generated from the card store by `just card header`: notes go below the end marker.
//! Uthros Research Craft {2}{U}
//! Artifact — Spacecraft, 0/8
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)
//! 3+ | Whenever you cast an artifact spell, draw a card. Put a charge counter on this Spacecraft.
//! 12+ | Flying
//! This Spacecraft gets +1/+0 for each artifact you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UthrosResearchCraft
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(8)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::ModifyPtBy {
                power: &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    yours(),
                ]))),
                toughness: &Amount::Fixed(0),
                signs: PtSigns::Plus,
            },
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::casts(you(), Filter::Types(Types::ARTIFACT))).effect(
            &sequence(&[
                draw(you(), 1),
                add_counters(this(), CounterKind::Charge, 1),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
