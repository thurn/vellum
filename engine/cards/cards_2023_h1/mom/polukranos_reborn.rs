// Generated from the card store by `just card header`: notes go below the end marker.
//! Polukranos Reborn {G}{G}{G}
//! Legendary Creature — Hydra, 4/5
//!
//! Reach
//! {6}{W/P}: Transform Polukranos Reborn. Activate only as a sorcery. ({W/P} can be paid with
//! either {W} or 2 life.)
//!
//! Polukranos, Engine of Ruin
//! Legendary Creature — Phyrexian Hydra, 6/6
//!
//! Reach, lifelink
//! Whenever Polukranos or another nontoken Hydra you control dies, create a 3/3 green and white
//! Phyrexian Hydra creature token with reach and a 3/3 green and white Phyrexian Hydra creature
//! token with lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Polukranos Reborn // Polukranos, Engine of Ruin
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Hydra),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static PHYREXIAN_HYDRA: CardDef = Token::PhyrexianHydraToken.keywords(Keywords::REACH).card();
static PHYREXIAN_HYDRA_2: CardDef = unprinted_token(
    "Phyrexian Hydra Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Phyrexian, Subtype::Hydra]),
    Colors::WHITE.union(Colors::GREEN),
    Some((3, 3)),
)
.keywords(Keywords::LIFELINK)
.card();

pub static CARD: CardDef = card_with_shape(
    Card::PolukranosReborn,
    PrintedShape::PolukranosReborn,
    &[
        Printed::PolukranosReborn
            .keywords(Keywords::REACH)
            .abilities(&[Ability::activated(Cost::mana(mana("{W/P}{6}")))
                .as_a_sorcery()
                .effect(&transform(this()))]),
        Printed::PolukranosEngineOfRuin
            .keywords(Keywords::LIFELINK.union(Keywords::REACH))
            .abilities(&[
                Ability::triggered(&TRIGGER_0).effect(&create_tokens_together(
                    you(),
                    &[(&PHYREXIAN_HYDRA, 1), (&PHYREXIAN_HYDRA_2, 1)],
                )),
            ]),
    ],
)
.creating(&[&PHYREXIAN_HYDRA, &PHYREXIAN_HYDRA_2]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
