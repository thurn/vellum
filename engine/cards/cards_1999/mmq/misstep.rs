// Generated from the card store by `just card header`: notes go below the end marker.
//! Misstep {1}{U}
//! Sorcery
//!
//! Creatures target player controls don't untap during that player's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Misstep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::CREATURE),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a Reassembling Skeleton returned after Misstep doesn't untap either")
                .interaction(&[Card::ReassemblingSkeleton, Card::SilvercoatLion])
                .battlefield(P0, &[Card::SilvercoatLion, Card::Swamp, Card::Swamp])
                .graveyard(P0, &[Card::ReassemblingSkeleton])
                .battlefield(P1, &[Card::Island; 3])
                .hand(P1, &[Card::Misstep])
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::SilvercoatLion),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Card::Misstep),
                    THEM.targets_player(ME),
                    Resolve,
                    THEM.passes(),
                    ME.activates(Card::ReassemblingSkeleton, 0),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.tapped(Card::SilvercoatLion, 1),
                    ME.tapped(Card::ReassemblingSkeleton, 1),
                ]),
        ];
}
