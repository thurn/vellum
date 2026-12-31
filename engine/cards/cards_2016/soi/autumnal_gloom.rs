// Generated from the card store by `just card header`: notes go below the end marker.
//! Autumnal Gloom {2}{G}
//! Enchantment
//!
//! {B}: Mill a card.
//! Delirium — At the beginning of your end step, if there are four or more card types among cards
//! in your graveyard, transform this enchantment.
//!
//! Ancient of the Equinox
//! Creature — Treefolk, 4/4
//!
//! Trample, hexproof
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AutumnalGloom,
    PrintedShape::AutumnalGloom,
    &[
        Printed::AutumnalGloom
            .abilities(&[
                Ability::activated(Cost::mana(mana("{B}"))).effect(&mill(you(), 1)),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ))
                    .effect(&transform(this())),
            ])
            .flavor_words(&[FlavorWord::new(1, "Delirium")]),
        Printed::AncientOfTheEquinox.keywords(Keywords::HEXPROOF.union(Keywords::TRAMPLE)),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Autumnal Gloom counts four card types in a graveyard and transforms")
                .interaction(&[
                    Card::SilvercoatLion,
                    Card::LightningBolt,
                    Card::Fireball,
                    Card::InfernalScarring,
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::AutumnalGloom])
                .graveyard(
                    P0,
                    &[
                        Card::SilvercoatLion,
                        Card::LightningBolt,
                        Card::Fireball,
                        Card::InfernalScarring,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::AutumnalGloom,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::AncientOfTheEquinox,
                        count: 1,
                    }),
                ]),
        ];
}
