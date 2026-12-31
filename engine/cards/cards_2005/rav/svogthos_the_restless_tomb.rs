// Generated from the card store by `just card header`: notes go below the end marker.
//! Svogthos, the Restless Tomb
//! Land
//!
//! {T}: Add {C}.
//! {3}{B}{G}: Until end of turn, this land becomes a black and green Plant Zombie creature with
//! "This creature's power and toughness are each equal to the number of creature cards in your
//! graveyard." It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SvogthosTheRestlessTomb
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{3}{B}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetColors(Colors::BLACK.union(Colors::GREEN)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Plant),
                Modification::AddSubtype(Subtype::Zombie),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetBasePt(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a Bayou pays both colors and it counts creature cards")
                .interaction(&["Bayou", "Walking Corpse"])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Svogthos, the Restless Tomb",
                        "Bayou",
                        "Bayou",
                        "Bayou",
                        "Bayou",
                        "Bayou",
                    ],
                )
                .graveyard(
                    P0,
                    &[
                        "Walking Corpse",
                        "Walking Corpse",
                        "Walking Corpse",
                        "Walking Corpse",
                        "Walking Corpse",
                    ],
                )
                .library(P0, &[Card::Island; 10])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    Action::activate(P0, "Svogthos, the Restless Tomb", 1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Svogthos, the Restless Tomb",
                        token: false,
                        power: 5,
                        toughness: 5,
                    }),
                ]),
        ];
}
