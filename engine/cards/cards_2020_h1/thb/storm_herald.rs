// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Herald {2}{R}
//! Creature — Human Shaman, 3/2
//!
//! Haste
//! When this creature enters, return any number of Aura cards from your graveyard to the
//! battlefield attached to creatures you control. Exile those Auras at the beginning of your next
//! end step. If those Auras would leave the battlefield, exile them instead of putting them
//! anywhere else.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormHerald
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&sequence(&[
            choose_any_number(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Aura),
                ),
                Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
            ),
            put_onto_attached(
                &onto_battlefield(those()),
                &Filter::All(&[creature(), yours()]),
            ),
            delay_with(1, those()),
            exile_instead_if_it_leaves(those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERALD: &str = Card::StormHerald;
    const STRENGTH: &str = Card::HolyStrength;
    const WARD: &str = Card::WhiteWard;

    /// An Aura that is left in the graveyard, so that choosing the others ends with "done".
    const LEFT: &str = Card::UnholyStrength;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[HERALD])
        .battlefield(
            P0,
            &[
                Prop::Vanilla,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .battlefield(P1, &[Prop::GreenCreature])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("the Auras returned go on creatures of your choice until your next end step")
            .interaction(&[STRENGTH, WARD, Card::Pacifism])
            .graveyard(P0, &[STRENGTH, Card::Pacifism, WARD])
            .actions(&[
                ME.casts(HERALD),
                Resolve,
                Resolve,
                ME.picks_up_to(STRENGTH),
                ME.picks_up_to(Card::Pacifism),
                ME.done_picking(),
                // Storm Herald and your other creature, and not the opponent's.
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(HERALD),
                ME.picks(HERALD),
                ME.pt(HERALD, 4, 4),
                ME.controls(Card::Pacifism, 1),
                ME.has(Zone::Graveyard, WARD, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, STRENGTH, 1),
                ME.has(Zone::Exile, Card::Pacifism, 1),
                ME.has(Zone::Graveyard, WARD, 1),
                ME.pt(HERALD, 3, 2),
            ]),
        // White Ward's protection from white is not there yet as Holy Strength enters with it, so
        // Holy Strength may be attached. It then comes off (see CR 704.5m) and is exiled.
        SETUP
            .titled("Auras return together, and one that leaves the battlefield is exiled")
            .interaction(&[STRENGTH, WARD, LEFT])
            .graveyard(P0, &[STRENGTH, WARD, LEFT])
            .actions(&[
                ME.casts(HERALD),
                Resolve,
                Resolve,
                ME.picks_up_to(WARD),
                ME.picks_up_to(STRENGTH),
                ME.done_picking(),
                ME.picks(HERALD),
                ME.picks(HERALD),
                ME.controls(WARD, 1),
                ME.controls(STRENGTH, 0),
                ME.has(Zone::Exile, STRENGTH, 1),
                ME.has(Zone::Graveyard, LEFT, 1),
            ]),
        SETUP
            .titled("an Aura that can enchant no creature of yours stays in the graveyard")
            .interaction(&[STRENGTH, Card::WildGrowth, LEFT])
            .graveyard(P0, &[Card::WildGrowth, STRENGTH, LEFT])
            .actions(&[
                ME.casts(HERALD),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::WildGrowth),
                ME.picks_up_to(STRENGTH),
                ME.done_picking(),
                ME.picks(Prop::Vanilla),
                ME.pt(Prop::Vanilla, 3, 3),
                ME.has(Zone::Graveyard, Card::WildGrowth, 1),
                ME.has(Zone::Graveyard, LEFT, 1),
            ]),
        SETUP
            .titled("two like creatures may take an Aura each or one of them both")
            .interaction(&[STRENGTH, Card::Pacifism, WARD, LEFT])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .graveyard(P0, &[STRENGTH, Card::Pacifism, WARD, LEFT])
            .actions(&[
                ME.casts(HERALD),
                Resolve,
                Resolve,
                ME.picks_up_to(STRENGTH),
                ME.picks_up_to(Card::Pacifism),
                ME.picks_up_to(WARD),
                ME.done_picking(),
                // The two are alike until one of them is to have an Aura.
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::Vanilla),
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(Prop::Vanilla),
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(HERALD),
                ME.controls(STRENGTH, 1),
                ME.controls(Card::Pacifism, 1),
                ME.controls(WARD, 1),
                ME.has(Zone::Graveyard, LEFT, 1),
            ]),
    ];
}
