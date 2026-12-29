// Generated from the card store by `just card header`: notes go below the end marker.
//! Imprison {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever a player activates an ability of enchanted creature with {T} in its activation cost
//! that isn't a mana ability, you may pay {1}. If you do, counter that ability. If you don't,
//! destroy this Aura.
//! Whenever enchanted creature attacks or blocks, you may pay {1}. If you do, tap the creature,
//! remove it from combat, and creatures it was blocking that had become blocked by only that
//! creature this combat become unblocked. If you don't, destroy this Aura.
// End of the generated card header.

use crate::prelude::*;

static ACTIVATES: Trigger = Trigger::of(
    TriggerEvent::Acts(Acts::of(vellum_card::Act::ActivatesAbility)),
    vellum_card::Subject::AttachedTo,
);

static BLOCKS: Trigger = Trigger::of(
    TriggerEvent::Blocks { what: None },
    vellum_card::Subject::AttachedTo,
);

static REMOVE: Effect = Effect::Keyword(&KeywordEffect::RemoveFromCombatUnblocking(
    Objects::AttachedTo,
));

pub static CARD: CardDef = Printed::Imprison
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&ACTIVATES)
            .only_if(&Condition::ActivationCostHasTap)
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_else(
                    if_you_do(),
                    &counter(Objects::TriggeredOn),
                    &destroy(this()),
                ),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo).also(&BLOCKS)
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_else(
                if_you_do(),
                &sequence(&[Effect::Tap(Objects::AttachedTo), REMOVE]),
                &destroy(this()),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMPRISON: &str = Card::Imprison;
    const SORCERER: &str = Card::ProdigalSorcerer;
    const ELVES: &str = Card::LlanowarElves;
    const DRAGON: &str = Card::ShivanDragon;
    const WURM: &str = Card::CrawWurm;

    /// P0 casts Imprison, with one Swamp left to pay {1}, on a creature P1 controls.
    const ENCHANTS: Scenario = Scenario::setup()
        .hand(P0, &[IMPRISON]);

    pub const SCENARIOS: &[Scenario] = &[
        ENCHANTS
            .titled("Paying counters an ability with {T} in its cost")
            .interaction(&[SORCERER])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .battlefield(P1, &[SORCERER])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(SORCERER),
                Resolve,
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.yes(),
                stack(0),
                ME.life(20),
                ME.has(Zone::Battlefield, IMPRISON, 1),
            ]),
        ENCHANTS
            .titled("Declining to pay destroys Imprison and leaves the ability alone")
            .interaction(&[SORCERER])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .battlefield(P1, &[SORCERER])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(SORCERER),
                Resolve,
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, IMPRISON, 1),
                Resolve,
                ME.life(19),
            ]),
        ENCHANTS
            .titled("Imprison's controller activating the enchanted creature triggers it too")
            .interaction(&[SORCERER])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, SORCERER])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(SORCERER),
                Resolve,
                ME.activates(SORCERER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                stack(0),
                THEM.life(20),
            ]),
        ENCHANTS
            .titled("A controller who can't pay loses Imprison without being asked")
            .interaction(&[SORCERER])
            .battlefield(P0, &[Card::Swamp])
            .battlefield(P1, &[SORCERER])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(SORCERER),
                Resolve,
                ME.passes(),
                THEM.activates(SORCERER, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.has(Zone::Graveyard, IMPRISON, 1),
                Resolve,
                ME.life(19),
            ]),
        ENCHANTS
            .titled("A mana ability with {T} does not trigger Imprison")
            .interaction(&[ELVES])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .battlefield(P1, &[ELVES])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(ELVES),
                Resolve,
                ME.passes(),
                THEM.activates(ELVES, 0),
                stack(0),
                ME.has(Zone::Battlefield, IMPRISON, 1),
            ]),
        ENCHANTS
            .titled("An ability without {T} does not trigger Imprison")
            .interaction(&[DRAGON])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .battlefield(P1, &[DRAGON, Card::Mountain])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(DRAGON),
                Resolve,
                ME.passes(),
                THEM.activates(DRAGON, 0),
                stack(1),
                Resolve,
                stack(0),
                ME.has(Zone::Battlefield, IMPRISON, 1),
            ]),
        ENCHANTS
            .titled("Paying removes an attacking enchanted creature from combat")
            .interaction(&[WURM])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, WURM])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(WURM),
                Resolve,
                ME.attacks_with(WURM),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.has(Zone::Battlefield, IMPRISON, 1),
            ]),
        ENCHANTS
            .titled("Paying taps a blocker and unblocks the attacker it alone blocked")
            .interaction(&[WURM])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, WURM])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.attacks_with(WURM),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, WURM),
                Resolve,
                ME.yes(),
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
        ENCHANTS
            .titled("An attacker blocked by another creature too stays blocked")
            .interaction(&[WURM])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, WURM])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.attacks_with(WURM),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, WURM),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                THEM.chooses(DecisionKind::BlockTarget, WURM),
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        ENCHANTS
            .titled("Declining as the enchanted creature blocks leaves the combat alone")
            .interaction(&[WURM])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, WURM])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(IMPRISON),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.attacks_with(WURM),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, WURM),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, IMPRISON, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
