//! What stops the exchange of blockers ([`vellum_card::KeywordEffect::ExchangeBlockers`]), how it
//! treats a band, and an ability that lasts one combat about a creature that left and returned.

use super::{
    DecisionKind, GROUND, ME, P0, P1, Pick, Resolve, Scenario, THEM, TurnStep, advance_to, names,
    stack,
};

const JARKELD: &str = names::GENERAL_JARKELD;
const ORCS: &str = names::BRASSCLAW_ORCS;
const WOLF: &str = names::WATCHWOLF;
const THOPTER: &str = names::ORNITHOPTER;
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const HERO: &str = names::BENALISH_HERO;
const FLOTILLA: &str = names::GOBLIN_FLOTILLA;
const BEAR: &str = names::GRIZZLY_BEARS;
const BLOCK: DecisionKind = DecisionKind::Blocker;
const TARGET: DecisionKind = DecisionKind::BlockTarget;

/// Player 0 blocks player 1's two attackers and has General Jarkeld.
const fn attacked(
    name: &'static str,
    mine: &'static [&'static str],
    theirs: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, mine)
        .battlefield(P1, theirs)
}

pub(super) const BLOCKERS: &[Scenario] = &[
    // The Orcs can't block a creature with power 2 (see CR 509.1b), so they go on blocking the 1/1
    // and nothing deals damage to the 2/2.
    attacked(
        "a blocker that may not block the other attacker stops the exchange of blockers",
        &[JARKELD, ORCS, THOPTER],
        &[MERFOLK, BEAR],
    )
    .interaction(&[ORCS, MERFOLK])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(MERFOLK),
        THEM.attacks_with(BEAR),
        ME.chooses(BLOCK, ORCS),
        ME.chooses(BLOCK, THOPTER),
        ME.chooses(TARGET, BEAR),
        ME.answers(BLOCK, Pick::Done),
        advance_to(2, TurnStep::DeclareBlockers),
        THEM.passes(),
        ME.activates(JARKELD, 0),
        ME.targets(MERFOLK),
        advance_to(2, TurnStep::PostcombatMain),
        THEM.controls(MERFOLK, 0),
        THEM.controls(BEAR, 1),
    ]),
    // The 1/1s attack as a band, so the 3/3 that comes to block one of them blocks both (see
    // CR 702.22h), and the 2/2 that it blocked before lives.
    attacked(
        "the exchange of blockers has the new blocker block the attacker's whole band",
        &[JARKELD, WOLF, THOPTER],
        &[HERO, MERFOLK, BEAR],
    )
    .interaction(&[HERO, MERFOLK])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.answers(
            DecisionKind::Attacker,
            Pick::Band {
                card: HERO,
                first: None,
            },
        ),
        THEM.answers(
            DecisionKind::Attacker,
            Pick::Band {
                card: MERFOLK,
                first: Some(HERO),
            },
        ),
        THEM.attacks_with(BEAR),
        ME.chooses(BLOCK, WOLF),
        ME.chooses(TARGET, BEAR),
        ME.chooses(BLOCK, THOPTER),
        ME.chooses(TARGET, MERFOLK),
        ME.answers(BLOCK, Pick::Done),
        advance_to(2, TurnStep::DeclareBlockers),
        THEM.passes(),
        ME.activates(JARKELD, 0),
        ME.targets(MERFOLK),
        ME.targets(BEAR),
        // The creature with banding is blocked by both, and divides its 1 damage.
        THEM.answers(DecisionKind::DamageDivision, Pick::Number { n: 1 }),
        // Its controller also divides what the 3/3 deals to the band (see CR 702.22k).
        THEM.answers(DecisionKind::DamageDivision, Pick::Number { n: 1 }),
        advance_to(2, TurnStep::PostcombatMain),
        ME.life(20),
        THEM.controls(BEAR, 1),
    ]),
];

pub(super) const RETURNED: &[Scenario] = &[
    // See CR 400.7: the Flotilla that blocks is a new object, which nobody's ability is about.
    Scenario::new("an ability of one combat forgets its source once it has left and returned")
        .interaction(&[names::CLOUDSHIFT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[FLOTILLA, names::PLAINS])
        .battlefield(P1, &[GROUND])
        .hand(P0, &[names::CLOUDSHIFT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            Resolve,
            THEM.passes(),
            ME.casts(names::CLOUDSHIFT),
            THEM.attacks_with(GROUND),
            ME.chooses(BLOCK, FLOTILLA),
            advance_to(2, TurnStep::DeclareBlockers),
            stack(0),
            advance_to(2, TurnStep::PostcombatMain),
            ME.controls(FLOTILLA, 0),
            THEM.controls(GROUND, 0),
        ]),
];
