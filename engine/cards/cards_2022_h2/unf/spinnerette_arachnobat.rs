// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinnerette, Arachnobat {3}{B}{G}
//! Legendary Creature — Spider Performer, 2/4
//!
//! Reach
//! When Spinnerette enters, open an Attraction.
//! As long as you control three or more Attractions, Spinnerette gets +2/+0 and has menace.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinneretteArachnobat
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&open_attractions(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Attraction),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOOTH: &str = Card::InformationBooth;
    const SPINNERETTE: &str = Card::SpinneretteArachnobat;
    const SHATTER: &str = Card::Shatter;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Spinnerette loses her bonus when the third Attraction is destroyed")
                .interaction(&[BOOTH, SHATTER])
                .battlefield(
                    P0,
                    &[
                        SPINNERETTE,
                        BOOTH,
                        BOOTH,
                        BOOTH,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[SHATTER])
                .actions(&[
                    ME.pt(SPINNERETTE, 4, 4),
                    ME.casts(SHATTER),
                    Resolve,
                    ME.pt(SPINNERETTE, 2, 4),
                ]),
        ];
}
