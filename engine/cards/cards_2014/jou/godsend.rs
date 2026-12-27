// Generated from the card store by `just card header`: notes go below the end marker.
//! Godsend {1}{W}{W}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +3/+3.
//! Whenever equipped creature blocks or becomes blocked by one or more creatures, you may exile one
//! of those creatures.
//! Your opponents can't cast spells with the same name as a card exiled with Godsend.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Godsend
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(
            &const {
                Trigger::blocks_or_becomes_blocked_by_one_or_more(vellum_card::Subject::AttachedTo)
            },
        )
        .effect(&sequence(&[
            may_choose(
                you(),
                Objects::Carried,
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::ExiledWithThis),
            when: When::Never,
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GODSEND: &str = Card::Godsend;
    const HOST: &str = Prop::Vanilla;
    const FLIER: &str = Prop::Flier;
    const BEARS: &str = Prop::GreenCreature;

    const LANDS: &[&str] = &[
        GODSEND,
        HOST,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Forest,
        Card::Forest,
    ];

    const MINE: Action = Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: BEARS,
        available: true,
    });
    const THEIRS: Action = Action::assert(Assertion::CastAvailable {
        player: P1,
        zone: Zone::Hand,
        card: BEARS,
        available: false,
    });

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Godsend exiles one of two blockers and stops opponents casting its name")
            .battlefield(P0, LANDS)
            .hand(P0, &[BEARS])
            .battlefield(P1, &[FLIER, BEARS, Card::Forest, Card::Forest])
            .hand(P1, &[BEARS])
            .actions(&[
                ME.activates(GODSEND, 3),
                Resolve,
                ME.pt(HOST, 5, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HOST),
                THEM.chooses(DecisionKind::Blocker, FLIER),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                stack(1),
                Resolve,
                ME.yes(),
                ME.picks(BEARS),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Graveyard, FLIER, 1),
                advance_to(1, TurnStep::PostcombatMain),
                MINE,
                advance_to(2, TurnStep::PrecombatMain),
                THEIRS,
            ]),
        Scenario::new("Godsend exiles no blocker if its controller declines")
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(GODSEND, 3),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HOST),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                stack(1),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has_cards(Zone::Exile, 0),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("Godsend exiles the creature that the equipped creature blocks")
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(GODSEND, 3),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                ME.chooses(DecisionKind::Blocker, HOST),
                stack(1),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, BEARS, 1),
                ME.controls(HOST, 1),
            ]),
    ];
}
