// Generated from the card store by `just card header`: notes go below the end marker.
//! Harness the Storm {2}{R}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell from your hand, you may cast target card with the
//! same name as that spell from your graveyard. (You still pay its costs.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarnessTheStorm
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_from(Players::You, instant_or_sorcery(), Zone::Hand) },
    )
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::SameNameAs(&Objects::TriggeredOn),
        ]),
    ))
    .effect(&may_cast_on(you(), target(), &CastTerms::PLAIN))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STORM: &str = Card::HarnessTheStorm;
    const BOLT: &str = Card::LightningBolt;
    const SHOCK: &str = Card::Shock;
    const COUNTER: &str = Card::Counterspell;
    const AXE: &str = Card::LightningAxe;
    const BEARS: &str = Card::GrizzlyBears;
    const MOUNTAIN: &str = Card::Mountain;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("casting a spell from hand casts its namesake from the graveyard")
            .interaction(&[BOLT, SHOCK])
            .battlefield(P0, &[STORM, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[BOLT])
            .graveyard(P0, &[BOLT, SHOCK])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
                ME.has(Zone::Graveyard, BOLT, 2),
                ME.has(Zone::Graveyard, SHOCK, 1),
            ]),
        Scenario::new("the namesake can still be cast after the spell from hand is countered")
            .interaction(&[BOLT])
            .battlefield(P0, &[STORM, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ISLAND, ISLAND])
            .hand(P0, &[BOLT])
            .hand(P1, &[COUNTER])
            .graveyard(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(COUNTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("the player may decline to cast the namesake")
            .interaction(&[BOLT])
            .battlefield(P0, &[STORM, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[BOLT])
            .graveyard(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                Resolve,
                THEM.life(17),
                ME.has(Zone::Graveyard, BOLT, 2),
            ]),
        Scenario::new("an additional cost of the namesake is paid")
            .interaction(&[AXE, SHOCK])
            .battlefield(P0, &[STORM, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[AXE, SHOCK, MOUNTAIN, ISLAND])
            .graveyard(P0, &[AXE])
            .actions(&[
                ME.casts(AXE),
                ME.picks(SHOCK),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, AXE),
                ME.picks(MOUNTAIN),
                ME.has(Zone::Graveyard, MOUNTAIN, 1),
                THEM.controls(BEARS, 0),
            ]),
        Scenario::new("an opponent's spell and a spell with another name cast nothing")
            .interaction(&[BOLT, SHOCK])
            .battlefield(P0, &[STORM, MOUNTAIN])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P0, &[SHOCK])
            .hand(P1, &[BOLT])
            .graveyard(P0, &[BOLT])
            .graveyard(P1, &[BOLT])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                THEM.life(18),
                ME.life(17),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
    ];
}
