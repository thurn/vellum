// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana of the Veil {1}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 3
//!
//! +1: Each player discards a card.
//! −2: Target player sacrifices a creature.
//! −6: Separate all permanents target player controls into two piles. That player sacrifices all
//! permanents in the pile of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianaOfTheVeil
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&discard(each_player(), 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::player())
            .effect(&sacrifice_chosen(target_player(), creature(), 1)),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                separate_permanents_for(
                    target_player(),
                    Filter::Any,
                    Some(vellum_card::prompt::PileConsequence::Sacrifice),
                ),
                sacrifice(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("The target sacrifices the second pile")
        .permanents(
            P0,
            &[Permanent::new(Card::LilianaOfTheVeil).counters(CounterKind::Loyalty, 6)],
        )
        .battlefield(P1, &[Card::Island, Prop::Vanilla])
        .actions(&[
            ME.activates(Card::LilianaOfTheVeil, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.picks_up_to(Prop::Vanilla),
            ME.done_picking(),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            THEM.controls(Prop::Vanilla, 1),
            THEM.has(Zone::Graveyard, Card::Island, 1),
        ])];
}
