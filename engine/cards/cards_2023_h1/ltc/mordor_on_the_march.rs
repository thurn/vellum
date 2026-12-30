// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordor on the March {3}{B}{R}
//! Sorcery
//!
//! Exile a creature card from your graveyard. Create a token that's a copy of it. It gains haste
//! until end of turn. Exile it at the beginning of the next end step.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MordorOnTheMarch
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            create_copy(you(), those()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(2, those()),
        ])),
        Ability::storm(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("storm makes a hasty copy of a different card for each spell before")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt, Card::MordorOnTheMarch])
            .graveyard(P0, &[Card::GrizzlyBears, Card::HillGiant])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::MordorOnTheMarch),
                Resolve,
                Resolve,
                ME.picks(Card::GrizzlyBears),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                ME.controls(Card::HillGiant, 1),
                ME.has(Zone::Exile, Card::GrizzlyBears, 1),
                ME.has(Zone::Exile, Card::HillGiant, 1),
            ]),
        Scenario::new("the copy is exiled at the beginning of the next end step")
            .hand(P0, &[Card::MordorOnTheMarch])
            .graveyard(P0, &[Card::GrizzlyBears])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(Card::MordorOnTheMarch),
                Resolve,
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.controls(Card::GrizzlyBears, 0),
            ]),
    ];
}
