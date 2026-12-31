// Generated from the card store by `just card header`: notes go below the end marker.
//! Skycat Sovereign {W}{U}
//! Creature — Elemental Cat, 1/1
//!
//! Flying
//! This creature gets +1/+1 for each other creature you control with flying.
//! {2}{W}{U}: Create a 1/1 white Cat Bird creature token with flying.
// End of the generated card header.
// Provisional (unread 342b61cb0655, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skycat Sovereign
static CAT_BIRD: CardDef = Token::CatBirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SkycatSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::FLYING),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::FLYING),
                ])))),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}{U}"))).effect(&create_tokens(
            you(),
            &CAT_BIRD,
            1,
        )),
    ])
    .card()
    .creating(&[&CAT_BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("skycat sovereign loses its boost when archetype takes flying away")
            .interaction(&["Abbey Griffin", "Archetype of Imagination"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Skycat Sovereign", "Abbey Griffin", "Abbey Griffin"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Archetype of Imagination"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Skycat Sovereign",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
            ]),
        Scenario::new("skycat sovereign counts another flier")
            .interaction(&["Abbey Griffin"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Skycat Sovereign", "Abbey Griffin", "Abbey Griffin"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Skycat Sovereign",
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
    ];
}
