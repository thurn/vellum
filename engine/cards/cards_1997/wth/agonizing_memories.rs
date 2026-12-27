// Generated from the card store by `just card header`: notes go below the end marker.
//! Agonizing Memories {2}{B}{B}
//! Sorcery
//!
//! Look at target player's hand and choose two cards from it. Put them on top of that player's
//! library in any order.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgonizingMemories
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            choose_cards_among(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                2,
            ),
            put_into_library(those(), LibraryPosition::TopAnyOrderByController),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEMORIES: &str = Card::AgonizingMemories;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Agonizing Memories lets its caster order two cards on the other library",
            )
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[MEMORIES])
            .hand(P1, &[Prop::Sorcery, Prop::Artifact, Prop::Vanilla])
            .actions(&[
                ME.casts(MEMORIES),
                ME.targets_player(THEM),
                Resolve,
                ME.picks(Prop::Sorcery),
                ME.picks(Prop::Artifact),
                ME.picks(Prop::Artifact),
                // Nobody has anything left to do, so the game runs on to the other player's draw,
                // which is the card the caster put on top.
                THEM.has(Zone::Hand, Prop::Artifact, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has_cards(Zone::Hand, 2),
                THEM.library_top(&[Prop::Sorcery]),
            ]),
        ];
}
