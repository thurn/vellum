// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekwood Devourer {5}{G}{G}
//! Creature — Treefolk, 7/5
//!
//! Trample
//! Whenever you attack with one or more creatures, untap up to X lands, where X is the greatest
//! power among those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekwoodDevourer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .where_x()
    .effect(&Effect::UntapUpTo {
        player: you(),
        count: Amount::Greatest(Stat::Power, &Objects::Carried),
        permanents: permanents(Filter::Types(Types::LAND)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEVOURER: &str = Card::ShriekwoodDevourer;
    /// "Return target ... nonland permanent ... to its owner's hand."
    const BOUNCE: &str = Prop::Removal;
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        // The Devourer's power, 7, is still read once it has left (see CR 608.2h).
        Scenario::new("An attacker that left untaps lands by the power it last had")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[DEVOURER])
            .permanents(P0, &[Permanent::new(FOREST).tapped()])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
            .hand(P1, &[BOUNCE])
            .actions(&[
                THEM.passes(),
                ME.attacks_with(DEVOURER),
                stack(1),
                THEM.casts(BOUNCE),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::ChooseUpTo, FOREST),
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                ME.tapped(FOREST, 0),
            ]),
    ];
}
