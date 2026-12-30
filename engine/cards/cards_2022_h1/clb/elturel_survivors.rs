// Generated from the card store by `just card header`: notes go below the end marker.
//! Elturel Survivors {3}{R}
//! Creature — Tiefling Peasant, 0/4
//!
//! Trample, myriad (Whenever this creature attacks, for each opponent other than defending player,
//! you may create a token copy that's tapped and attacking that player or a planeswalker they
//! control. Exile the tokens at end of combat.)
//! As long as this creature is attacking, it gets +X/+0, where X is the number of lands defending
//! player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::DefendingPlayer),
])));

pub static CARD: CardDef = Printed::ElturelSurvivors
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::myriad(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, Filter::Attacking)),
            modifications: &[Modification::plus_pt_by(&THEIR_LANDS, &Amount::Fixed(0))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SURVIVORS: &str = Card::ElturelSurvivors;

    pub const SCENARIOS: &[Scenario] = &[
        // The myriad trigger is still on the stack, so there is one Elturel Survivors.
        Scenario::new("only the attacked player's lands count among three players")
            .seats(3)
            .battlefield(P0, &[SURVIVORS, Card::Mountain])
            .battlefield(P1, &[Card::Island; 5])
            .battlefield(P2, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.pt(SURVIVORS, 0, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SURVIVORS),
                ME.answers(
                    DecisionKind::AttackTarget,
                    Pick::Player {
                        player: P2,
                    },
                ),
                ME.pt(SURVIVORS, 3, 4),
                // Myriad offers a copy attacking the other opponent, whose five lands it counts.
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                Player(P2).life(17),
                ME.controls(SURVIVORS, 1),
                ME.pt(SURVIVORS, 0, 4),
            ]),
    ];
}
