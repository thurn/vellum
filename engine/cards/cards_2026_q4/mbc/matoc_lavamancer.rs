// Generated from the card store by `just card header`: notes go below the end marker.
//! Matoc, Lavamancer {3}{R}
//! Legendary Creature — Human Barbarian Wizard, 2/3
//!
//! Whenever a source you control deals damage, if at least one permanent or player was dealt
//! exactly 2 of that damage, exile the top card of your library. You may play it until the end of
//! your next turn.
//! {R}, {T}, Exile two cards from your graveyard: Matoc deals 2 damage to any other target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a source you control deals damage, if at least one permanent or player was dealt
/// exactly 2 of that damage".
const DEALS_EXACTLY_TWO: Trigger =
    Trigger::deals_exactly_to_any(Subject::A(Filter::Whose(&Players::You)), 2);

pub static CARD: CardDef = Printed::MatocLavamancer
    .abilities(&[
        Ability::triggered(&DEALS_EXACTLY_TWO).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[
                CostPart::TAP,
                CostPart::exile(2, Zone::Graveyard, Filter::Any),
            ],
        ))
        .target(&TargetSpec::any_target().other())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MATOC: &str = Card::MatocLavamancer;
    const BOLT: &str = Card::ForkedBolt;
    const PYRE: &str = Card::Pyroclasm;
    const ELK: &str = Prop::Vanilla;
    const LAND: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "one spell that deals 2 damage to each of several creatures triggers Matoc once",
        )
        .interaction(&[PYRE])
        .battlefield(P0, &[MATOC, Card::Mountain, Card::Mountain])
        .battlefield(P1, &[ELK, ELK])
        .hand(P0, &[PYRE])
        .library(P0, &[LAND, Card::Island])
        .actions(&[
            ME.casts(PYRE),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, LAND, 1),
            ME.has_cards(Zone::Exile, 1),
            ME.plays(LAND),
            ME.controls(LAND, 1),
        ]),
        // The spell deals 2 damage in all, but no one permanent or player is dealt 2 of it.
        Scenario::new("1 damage to each of two players doesn't trigger Matoc")
            .interaction(&[BOLT])
            .battlefield(P0, &[MATOC, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.target_count(2),
                ME.targets_player(ME),
                ME.targets_player(THEM),
                Resolve,
                ME.life(19),
                THEM.life(19),
                stack(0),
            ]),
        Scenario::new("3 damage to one player doesn't trigger Matoc")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[MATOC, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                stack(0),
            ]),
        Scenario::new("an opponent's 2 damage doesn't trigger Matoc")
            .interaction(&[Card::Shock])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[MATOC])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::Shock])
            .actions(&[
                THEM.casts(Card::Shock),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
                stack(0),
            ]),
        // The damage a spell deals after its shield prevents some is dealt at a time of its own.
        Scenario::new("damage dealt by a prevention shield triggers Matoc")
            .interaction(&[Card::DeflectingPalm])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[MATOC, Card::Mountain, Card::Plains])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::DeflectingPalm])
            .library(P0, &[LAND, Card::Island])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                ME.casts(Card::DeflectingPalm),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(18),
                ME.has(Zone::Exile, LAND, 1),
            ]),
        Scenario::new("Matoc's own ability deals exactly 2 damage and triggers it")
            .battlefield(P0, &[MATOC, Card::Mountain])
            .graveyard(P0, &[Card::Island, Card::Island])
            .library(P0, &[LAND])
            .actions(&[
                ME.activates(MATOC, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                stack(1),
                Resolve,
                ME.has(Zone::Exile, LAND, 1),
            ]),
    ];
}
