// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarring Memories {3}{B}
//! Sorcery — Lesson
//!
//! You may cast this spell as though it had flash if you control an attacking legendary creature.
//! Target opponent sacrifices a creature of their choice, discards a card, and loses 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An attacking legendary creature you control".
static ATTACKING_LEGEND: Objects = permanents(Filter::All(&[
    creature_you_control(),
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Attacking,
]));

pub static CARD: CardDef = Printed::ScarringMemories
    .flash_if(&exists(&ATTACKING_LEGEND))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), creature(), 1),
            discard(target_player(), 1),
            lose_life(target_player(), 3),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEMORIES: &str = Card::ScarringMemories;
    const SPIRIT: &str = Prop::Flier;
    const BEARS: &str = Prop::GreenCreature;
    const LEGEND: &str = Card::IsamaruHoundOfKonda;
    const SWAMP: &str = Card::Swamp;
    const LANDS_AND_LEGEND: &[&str] = &[SWAMP, SWAMP, SWAMP, SWAMP, LEGEND];
    const LANDS_AND_CREATURES: &[&str] = &[SWAMP, SWAMP, SWAMP, SWAMP, LEGEND, SPIRIT];

    const fn can_cast(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: MEMORIES,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An attacking legendary creature lets its controller cast this in combat")
            .interaction(&[LEGEND])
            .hand(P0, &[MEMORIES])
            .hand(P1, &[Card::Island])
            .battlefield(P0, LANDS_AND_LEGEND)
            .battlefield(P1, &[BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LEGEND),
                can_cast(true),
                ME.casts(MEMORIES),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.has(Zone::Graveyard, Card::Island, 1),
                THEM.life(17),
            ]),
        Scenario::new("A legendary creature that stays home does not give this flash")
            .interaction(&[LEGEND])
            // The creature with flash gives P0 something else to do in combat.
            .hand(P0, &[MEMORIES, Prop::FlashCreature])
            .battlefield(P0, LANDS_AND_CREATURES)
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPIRIT),
                ME.done_attacking(),
                can_cast(false),
            ]),
    ];
}
