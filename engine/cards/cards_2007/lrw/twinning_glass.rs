// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinning Glass {4}
//! Artifact
//!
//! {1}, {T}: You may cast a spell from your hand without paying its mana cost if it has the same
//! name as a spell that was cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinningGlass
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &CastTerms::FREE.spells(&Filter::SameNameAsSpellCastThisTurn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLASS: &str = Card::TwinningGlass;
    const BOLT: &str = Card::LightningBolt;
    const OTHER: &str = Prop::UntargetedSpell;
    const COUNTER: &str = Card::Counterspell;
    const BEARS: &str = Card::GrizzlyBears;
    const MOUNTAIN: &str = Card::Mountain;
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a second copy of a spell cast this turn is cast free, and no other spell")
            .interaction(&[BOLT])
            .battlefield(P0, &[GLASS, MOUNTAIN, ISLAND])
            .hand(P0, &[BOLT, BOLT, OTHER])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.activates(GLASS, 0),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                ME.has(Zone::Hand, OTHER, 1),
            ]),
        Scenario::new("a countered creature spell of another player counts, at instant speed")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GLASS, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[BEARS, COUNTER])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[BEARS])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(COUNTER),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.passes(),
                ME.activates(GLASS, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("a spell cast on the turn before counts no more")
            .interaction(&[BOLT])
            .battlefield(P0, &[GLASS, MOUNTAIN, ISLAND])
            .hand(P0, &[BOLT, BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.activates(GLASS, 0),
                THEM.life(17),
                ME.has(Zone::Hand, BOLT, 1),
            ]),
    ];
}
