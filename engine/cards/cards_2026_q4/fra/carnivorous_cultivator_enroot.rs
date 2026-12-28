// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnivorous Cultivator {1}{G}
//! Creature — Elf Warlock, 2/3
//!
//! Deathtouch
//! This creature enters prepared.
//! Whenever this creature deals combat damage to a player, return target land card from your
//! graveyard to your hand.
//!
//! Enroot {G}
//! Sorcery
//!
//! Search your library for a land card, put it into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CarnivorousCultivatorEnroot,
    PrintedShape::CarnivorousCultivator,
    &[
        Printed::CarnivorousCultivator
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[
                Ability::replacing(&Replacement::ENTERS_PREPARED),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .target(&TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                    ))
                    .effect(&return_to_hand(target())),
            ]),
        Printed::Enroot.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::Types(Types::LAND),
            Found::IntoGraveyard,
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::CarnivorousCultivatorEnroot;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Carnivorous Cultivator returns the land that Enroot buried")
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Forest; 3])
                .library(P0, &[Card::Forest, Card::Island, Card::Island])
                .actions(&[
                    ME.casts("Carnivorous Cultivator"),
                    Resolve,
                    ME.casts_face("Enroot", FaceIx::BACK),
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.passes(),
                    ME.attacks_with("Carnivorous Cultivator"),
                    advance_to(3, TurnStep::CombatDamage),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::Forest, 0),
                    THEM.life(18),
                ]),
        ];
}
