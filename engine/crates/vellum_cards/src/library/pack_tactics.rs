//! What a player attacked with this combat and what is attacking now: pack tactics, whose "if you
//! attacked with creatures with total power 6 or greater this combat" adds up the attackers as
//! they were declared ([CR 508.1k]), and "as long as it's attacking alone" ([CR 506.5]).
//!
//! [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
//! [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// A 2/2 with "Pack tactics — [...] put a +1/+1 counter on this creature."
const GNOLL: &str = names::GNOLL_HUNTER;
/// A 2/1 that can't be blocked as long as it's attacking alone.
const MALISON: &str = names::YUAN_TI_MALISON;
/// A 2/3 whose attack creates two 1/1 Humans that are tapped and attacking.
const GARRISON: &str = names::HANWEIR_GARRISON;
/// "Attacking creatures you control get +1/+0."
const ORIFLAMME: &str = names::ORCISH_ORIFLAMME;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// A 4/4 with flying.
const AIR: &str = names::AIR_ELEMENTAL;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const BOUNCE: &str = props::REMOVAL.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

const COMBAT: Scenario = Scenario::setup().at(1, P0, TurnStep::BeginningOfCombat);

const TOTAL_POWER: &[Scenario] = &[
    COMBAT
        .titled("attackers with total power 6 put a counter on Gnoll Hunter")
        .interaction(&[AIR])
        .battlefield(P0, &[GNOLL, AIR])
        .actions(&[
            ME.attacks_with(GNOLL),
            ME.attacks_with(AIR),
            stack(1),
            Resolve,
            ME.pt(GNOLL, 3, 3),
        ]),
    COMBAT
        .titled("attackers with total power 5 don't trigger pack tactics")
        .battlefield(P0, &[GNOLL, WOLF])
        .actions(&[
            ME.attacks_with(GNOLL),
            ME.attacks_with(WOLF),
            stack(0),
            ME.pt(GNOLL, 2, 2),
        ]),
    // The attackers declared have total power 4. The Humans make it 6 only after the trigger's
    // condition was asked, and they never attacked (see CR 508.4), so nothing triggers for them.
    COMBAT
        .titled("tokens put onto the battlefield attacking don't bring about pack tactics")
        .interaction(&[GARRISON])
        .battlefield(P0, &[GNOLL, GARRISON])
        .actions(&[
            ME.attacks_with(GNOLL),
            ME.attacks_with(GARRISON),
            stack(1),
            Resolve,
            ME.attacking("Human Token", 2),
            stack(0),
            ME.pt(GNOLL, 2, 2),
        ]),
    // 2 + 2, and 1 for each from an effect that begins as they become attacking creatures.
    COMBAT
        .titled("a bonus of attacking creatures counts for pack tactics")
        .interaction(&[ORIFLAMME])
        .battlefield(P0, &[GNOLL, BEARS, ORIFLAMME])
        .actions(&[
            ME.attacks_with(GNOLL),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            ME.pt(GNOLL, 4, 3),
        ]),
    // The condition is asked again as the ability resolves (see CR 603.4), of what attacked.
    COMBAT
        .titled("an attacker that has left still counts as pack tactics resolves")
        .interaction(&[AIR])
        .battlefield(P0, &[GNOLL, AIR])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOUNCE])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(GNOLL),
            ME.attacks_with(AIR),
            stack(1),
            THEM.casts(BOUNCE),
            // The spell resolves at once, because nobody can respond.
            THEM.targets(AIR),
            ME.has(Zone::Hand, AIR, 1),
            Resolve,
            ME.pt(GNOLL, 3, 3),
        ]),
    COMBAT
        .titled("pack tactics counts the attackers of this combat alone")
        .interaction(&[AIR, ASSAULT])
        .battlefield(P0, &[GNOLL, AIR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .actions(&[
            ME.attacks_with(GNOLL),
            ME.attacks_with(AIR),
            Resolve,
            ME.pt(GNOLL, 3, 3),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GNOLL),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::EndOfCombat),
            ME.pt(GNOLL, 3, 3),
        ]),
];

const ATTACKING_ALONE: &[Scenario] = &[
    COMBAT
        .titled("Yuan-Ti Malison attacking alone can't be blocked")
        .battlefield(P0, &[MALISON])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.attacks_with(MALISON),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(18),
        ]),
    COMBAT
        .titled("Yuan-Ti Malison attacking with another creature can be blocked")
        .battlefield(P0, &[MALISON, BEARS])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.attacks_with(MALISON),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, ELK),
            THEM.chooses(DecisionKind::BlockTarget, MALISON),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, MALISON, 1),
        ]),
    // It attacked with another creature, and is the only one attacking as blocks are declared.
    COMBAT
        .titled("Yuan-Ti Malison is attacking alone once the other attacker has left")
        .battlefield(P0, &[MALISON, BEARS])
        .battlefield(P1, &[ELK, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOUNCE])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(MALISON),
            ME.attacks_with(BEARS),
            THEM.casts(BOUNCE),
            // The spell resolves at once, because nobody can respond.
            THEM.targets(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(18),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(GNOLL, TOTAL_POWER), (MALISON, ATTACKING_ALONE)];
