// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhaustion {2}{U}
//! Sorcery
//!
//! Creatures and lands target opponent controls don't untap during their next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exhaustion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::CREATURE.union(Types::LAND)),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a Reassembling Skeleton returned after Exhaustion doesn't untap either")
                .interaction(&[Card::ReassemblingSkeleton, Card::SilvercoatLion])
                .battlefield(P0, &[Card::SilvercoatLion, Card::Swamp, Card::Swamp])
                .graveyard(P0, &[Card::ReassemblingSkeleton])
                .battlefield(P1, &[Card::Island; 3])
                .hand(P1, &[Card::Exhaustion])
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::SilvercoatLion),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Card::Exhaustion),
                    Resolve,
                    THEM.passes(),
                    ME.activates(Card::ReassemblingSkeleton, 0),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.tapped(Card::SilvercoatLion, 1),
                    ME.tapped(Card::ReassemblingSkeleton, 1),
                ]),
        ];
}
