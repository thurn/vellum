// Generated from the card store by `just card header`: notes go below the end marker.
//! Saryth, the Viper's Fang {2}{G}{G}
//! Legendary Creature — Human Warlock, 3/4
//!
//! Other tapped creatures you control have deathtouch.
//! Other untapped creatures you control have hexproof.
//! {1}, {T}: Untap another target creature or land you control.
// End of the generated card header.
// Provisional (unread 5b1a906fb80d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarythTheVipersFang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                    ]),
                )
                .other(),
            )
            .effect(&Effect::Untap(target())),
    ])
    .card();
