// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarlet Witch, Chaotic Avenger {2}{U}{R}
//! Legendary Creature — Mutant Warlock Hero, 3/3
//!
//! Flying
//! Whenever Scarlet Witch deals combat damage to a player, look at the top two cards of your
//! library, then exile them face down. Then you may cast a Hero or noncreature spell from among
//! cards exiled with Scarlet Witch without paying its mana cost.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HERO_OR_NONCREATURE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Hero),
    Filter::Not(&Filter::Types(Types::CREATURE)),
]);

static CAST_HERO_OR_NONCREATURE: CastTerms = CastTerms {
    spell: Some(&HERO_OR_NONCREATURE),
    ..CastTerms::FREE
};

pub static CARD: CardDef = Printed::ScarletWitchChaoticAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinkedSeenBy {
                    cards: top_of_library(&you(), 2),
                    viewer: you(),
                },
            )),
            may_cast_on(you(), exiled_with_this(), &CAST_HERO_OR_NONCREATURE),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WITCH: &str = Card::ScarletWitchChaoticAvenger;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Scarlet Witch: combat damage exiles two face down and offers only noncreature")
        .interaction(&[Card::LightningBolt])
        .battlefield(P0, &[WITCH])
        .library(P0, &[Card::GrizzlyBears, Card::LightningBolt])
        .actions(&[
            ME.attacks_with(WITCH),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Exile, Card::GrizzlyBears, 1),
        ])];
}
