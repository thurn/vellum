// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo, Field Researcher {1}{G}{W}{U}
//! Legendary Planeswalker — Tamiyo, loyalty 4
//!
//! +1: Choose up to two target creatures. Until your next turn, whenever either of those creatures
//! deals combat damage, you draw a card.
//! −2: Tap up to two target nonland permanents. They don't untap during their controller's next
//! untap step.
//! −7: Draw three cards. You get an emblem with "You may cast spells from your hand without paying
//! their mana costs."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EMBLEM: CardDef = card(
    "Tamiyo, Field Researcher Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange::cast_without_paying(
            you(),
            Filter::Any,
            Some(Zone::Hand),
        ))]),
    ],
);

pub static CARD: CardDef = Printed::TamiyoFieldResearcher
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&delay_with(3, target())),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::activated(Cost::loyalty(-7))
            .effect(&sequence(&[draw(you(), 3), get_emblem(you(), &EMBLEM)])),
        // Each creature that deals combat damage triggers it once for all it deals at one time.
        Ability::triggered(
            &Trigger::deals_in_all(
                vellum_card::Subject::Carried(Filter::Any),
                vellum_card::Dealing::Combat,
            )
            .until(Duration::UntilYourNextTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAMIYO: &str = Card::TamiyoFieldResearcher;
    const BEARS: &str = Card::GrizzlyBears;
    const TRAMPLER: &str = Card::WarMammoth;
    const BLOCKER: &str = Prop::Vanilla;
    const LIBRARY: &[&str] = &[Card::Island; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::setup()
            .titled("Tamiyo draws once for each of two creatures that deal combat damage")
            .battlefield(P0, &[TAMIYO, BEARS, TRAMPLER])
            .library(P0, LIBRARY)
            .actions(&[
                ME.activates(TAMIYO, 0),
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(TRAMPLER),
                ME.chooses(DecisionKind::TriggerOrder, TAMIYO),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.has_cards(Zone::Hand, 2),
            ]),
        // The creature with trample damages its blocker and the player at one time.
        Scenario::setup()
            .titled("Tamiyo draws one card for a creature that damages its blocker and a player")
            .battlefield(P0, &[TAMIYO, TRAMPLER])
            .battlefield(P1, &[BEARS])
            .library(P0, LIBRARY)
            .actions(&[
                ME.activates(TAMIYO, 0),
                ME.target_count(1),
                ME.targets(TRAMPLER),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TRAMPLER),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::setup()
            .titled("Tamiyo watches an opponent's creature until her controller's next turn")
            .battlefield(P0, &[TAMIYO])
            .battlefield(P1, &[BEARS])
            .library(P0, LIBRARY)
            .library(P1, LIBRARY)
            .actions(&[
                ME.activates(TAMIYO, 0),
                ME.target_count(1),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::setup()
            .titled("Tamiyo keeps a tapped permanent from untapping")
            .battlefield(P0, &[TAMIYO])
            .battlefield(P1, &[BLOCKER])
            .library(P1, LIBRARY)
            .actions(&[
                ME.activates(TAMIYO, 1),
                ME.target_count(1),
                ME.targets(BLOCKER),
                Resolve,
                THEM.tapped(BLOCKER, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(BLOCKER, 1),
            ]),
        Scenario::setup()
            .titled("Tamiyo's emblem casts a spell from hand without paying")
            .permanents(
                P0,
                &[Permanent::new(TAMIYO).counters(CounterKind::Loyalty, 7)],
            )
            .library(P0, LIBRARY)
            .hand(P0, &[BLOCKER])
            .actions(&[
                ME.activates(TAMIYO, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 4),
                Action::Cast {
                    player: P0,
                    card: BLOCKER,
                    face: FaceIx::FRONT,
                    costs: Castings::FREE,
                },
                Resolve,
                ME.controls(BLOCKER, 1),
            ]),
    ];
}
