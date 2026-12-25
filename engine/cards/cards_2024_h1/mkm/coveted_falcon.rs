// Generated from the card store by `just card header`: notes go below the end marker.
//! Coveted Falcon {1}{U}{U}
//! Artifact Creature — Bird, 1/4
//!
//! Flying
//! Whenever this creature attacks, gain control of target permanent you own but don't control.
//! Disguise {1}{U}
//! When this creature is turned face up, target opponent gains control of any number of target
//! permanents you control. Draw a card for each one they gained control of this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent you own but don't control."
const OWNED_NOT_CONTROLLED: Filter = Filter::All(&[
    Filter::Owned(&Players::You),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

/// "Target opponent gains control of any number of target permanents you control. Draw a card
/// for each one they gained control of this way."
static GIVE_AWAY: Effect = sequence(&[
    modify(
        nth_target(1),
        &[Modification::ControlBy(&target_player())],
        Duration::Indefinite,
    ),
    Effect::Draw {
        player: Players::You,
        // Those you no longer control: none when the opponent was an illegal target and so
        // gained nothing.
        count: Amount::Count(&Objects::Matching(
            &nth_target(1),
            Filter::Not(&Filter::Whose(&Players::You)),
        )),
    },
]);

pub static CARD: CardDef = Printed::CovetedFalcon
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&modify(
            target(),
            &[Modification::ControlBy(&Players::You)],
            Duration::Indefinite,
        ))
        .target(&TargetSpec::permanent(OWNED_NOT_CONTROLLED)),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::permanent(yours()).range(0, u8::MAX),
            ])
            .effect(&GIVE_AWAY),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FALCON: &str = Card::CovetedFalcon;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Coveted Falcon turned face up gives away two lands, draws two and can take one back",
    )
    .hand(P0, &[FALCON])
    .battlefield(
        P0,
        &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, MOUNTAIN],
    )
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .actions(&[
        ME.casts_face(FALCON, FaceIx::DOWN_WARD),
        Resolve,
        Action::TurnFaceUp {
            player: P0,
            card: FALCON,
        },
        ME.target_count(2),
        ME.targets(FOREST),
        ME.targets(MOUNTAIN),
        Resolve,
        THEM.controls(FOREST, 1),
        THEM.controls(MOUNTAIN, 1),
        ME.has_cards(Zone::Hand, 2),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(FALCON),
        ME.targets(FOREST),
        Resolve,
        ME.controls(FOREST, 1),
        THEM.controls(MOUNTAIN, 1),
    ])];
}
