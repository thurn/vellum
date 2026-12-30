// Generated from the card store by `just card header`: notes go below the end marker.
//! Selenia, the Cursed Heart {4}{W}{B}
//! Legendary Creature — Angel Warrior, 2/5
//!
//! Flying, lifelink
//! If you would gain life, you gain twice that much life instead.
//! When Selenia dies, create a legendary black Aura Curse enchantment token named Selenia's Curse
//! attached to target opponent. The token has enchant player and "If enchanted player would lose
//! life, they lose twice that much life instead."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SELENIAS_CURSE: CardDef = vellum_card::card(
    "Selenia's Curse",
    &[Face {
        name: "Selenia's Curse",
        supertypes: Supertypes::LEGENDARY,
        types: Types::ENCHANTMENT,
        subtypes: vellum_card::words::SubtypeWords::new(Subtypes::of(&[
            Subtype::Aura,
            Subtype::Curse,
        ])),
        colors: Colors::BLACK,
        abilities: &[
            Ability::spell().target(&TargetSpec::player()),
            Ability::replacing(&Replacement::multiplies_life_lost(Players::Enchanted, 2)),
        ],
        ..Face::EMPTY
    }],
);

pub static CARD: CardDef = Printed::SeleniaTheCursedHeart
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::replacing(&Replacement::multiplies_life_gained(Players::You, 2)),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::trigger::Subject::This,
        ))
        .target(&TargetSpec::opponent())
        .effect(&create_tokens_attached_to_player(
            you(),
            &SELENIAS_CURSE,
            Amount::Fixed(1),
            target_player(),
        )),
    ])
    .card()
    .creating(&[&SELENIAS_CURSE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELENIA: &str = Card::SeleniaTheCursedHeart;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Selenia doubles life gain")
            .battlefield(P0, &[SELENIA])
            .actions(&[
                ME.attacks_with(SELENIA),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(24),
                THEM.life(18),
            ]),
        Scenario::new(
            "Selenia's Curse doubles life loss only for the targeted opponent in 3-player",
        )
        .interaction(&[Card::Murder, Card::LightningBolt])
        .seats(3)
        .battlefield(
            P0,
            &[
                SELENIA,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(
            P0,
            &[Card::Murder, Card::LightningBolt, Card::LightningBolt],
        )
        .actions(&[
            ME.casts(Card::Murder),
            Resolve,
            // Target P1 with Selenia's Curse.
            ME.targets_player(Player(P1)),
            Resolve,
            ME.controls("Selenia's Curse", 1),
            ME.casts(Card::LightningBolt),
            ME.targets_player(Player(P1)),
            Resolve,
            Player(P1).life(14),
            ME.casts(Card::LightningBolt),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(17),
        ]),
    ];
}
