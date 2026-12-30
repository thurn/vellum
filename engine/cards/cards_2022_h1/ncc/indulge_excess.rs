// Generated from the card store by `just card header`: notes go below the end marker.
//! Indulge {2}{R}
//! Sorcery
//!
//! Whenever a creature you control attacks this turn, create a 1/1 green and white Citizen creature
//! token that's tapped and attacking.
//!
//! Excess {1}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Create a Treasure token for each creature you controlled that dealt combat damage to a player
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Arrival, Subject, TriggerEvent};

static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::IndulgeExcess,
    PrintedShape::Indulge,
    &[
        Printed::Indulge.abilities(&[
            Ability::spell().effect(&grant_trigger(1)),
            Ability::triggered(
                &Trigger::of(TriggerEvent::Attacks, Subject::A(creature_you_control()))
                    .until(Duration::EndOfTurn),
            )
            .effect(&create_attacking_tokens(
                you(),
                &CITIZEN,
                1,
                each_opponent(),
            )),
        ]),
        Printed::Excess
            .abilities(&[Ability::spell().effect(&create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Tally(Players::You, Tally::CombatSourcesToPlayers, Span::ThisTurn),
                Arrival::NONE,
            ))])
            .casting(&[CastingOption::Aftermath]),
    ],
)
.creating(&[&CITIZEN, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOTH: &str = Card::IndulgeExcess;
    const CITIZEN: &str = "Citizen Token";
    const TREASURE: &str = "Treasure Token";

    /// Excess, from the graveyard.
    const EXCESS: Action = Action::Cast {
        player: P0,
        card: BOTH,
        face: FaceIx::BACK,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The Citizen deals combat damage too, and the creature that stayed home deals none.
        Scenario::new("Indulge's Citizen attacks, and Excess counts it and the attacker")
            .battlefield(P0, &[Prop::Flier, Prop::GreenCreature])
            .permanents(P0, &[Permanent::new(Card::Mountain); 5])
            .hand(P0, &[BOTH])
            .actions(&[
                ME.casts(BOTH),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Flier),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.token_pt(CITIZEN, 1, 1),
                ME.colored(
                    Zone::Battlefield,
                    CITIZEN,
                    Colors::GREEN.union(Colors::WHITE),
                ),
                EXCESS,
                Resolve,
                ME.controls(TREASURE, 2),
                ME.has(Zone::Exile, BOTH, 1),
            ]),
        // It dealt damage in both combat damage steps, and it is no longer on the battlefield.
        Scenario::new("Excess counts a creature with double strike once, though it has left")
            .interaction(&[Card::ViashinoSlaughtermaster, Card::VillageRites])
            .battlefield(
                P0,
                &[
                    Card::ViashinoSlaughtermaster,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[BOTH])
            .hand(P0, &[Card::VillageRites])
            .library(P0, &[Prop::Flier, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::ViashinoSlaughtermaster),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(Card::VillageRites),
                Resolve,
                EXCESS,
                Resolve,
                ME.controls(TREASURE, 1),
            ]),
        Scenario::new("Excess counts no creature that dealt combat damage to a creature alone")
            .battlefield(P0, &[Prop::GreenCreature, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature])
            .graveyard(P0, &[BOTH])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                EXCESS,
                Resolve,
                ME.controls(TREASURE, 0),
            ]),
    ];
}
