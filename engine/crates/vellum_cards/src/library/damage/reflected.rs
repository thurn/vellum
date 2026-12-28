//! "If damage from a creature source is prevented this way, this deals that much damage to that
//! creature. If damage from a noncreature source is prevented this way, this deals that much damage
//! to the source's controller" ([`vellum_card::KeywordEffect::ReflectPrevented`]): the spell deals
//! the damage right after its shield prevents some ([CR 615.5]): "The prevention takes place at the
//! time the original event would have happened; the rest of the effect takes place immediately
//! afterward."
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

pub const COMEUPPANCE: &str = names::COMEUPPANCE;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const BEARS: &str = names::GRIZZLY_BEARS;
const SPIDER: &str = names::GIANT_SPIDER;
const PUNK: &str = names::SPIDER_PUNK;
const WALKER: &str = props::PLANESWALKER.card;
const RED: &str = names::MOUNTAIN;
const WHITE: &str = names::PLAINS;

pub const DEALT_BACK: &[Scenario] = &[
    // The 2/4 would die if the two attackers' damage were added up.
    Scenario::new("Comeuppance deals each attacker as much as that attacker would have dealt")
        .interaction(&[SPIDER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WHITE; 4])
        .hand(P0, &[COMEUPPANCE])
        .battlefield(P1, &[BEARS, SPIDER])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.casts(COMEUPPANCE),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(SPIDER),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(SPIDER, 1),
        ]),
    // The stack is empty after the Bolt: the damage dealt back used no ability.
    Scenario::new("Comeuppance deals a spell's damage to the spell's controller")
        .interaction(&[BOLT])
        .battlefield(P0, &[WHITE; 4])
        .hand(P0, &[COMEUPPANCE])
        .battlefield(P1, &[RED])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(COMEUPPANCE),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.life(20),
            THEM.life(17),
            stack(0),
        ]),
    Scenario::new("Comeuppance protects your planeswalker and not your creature")
        .interaction(&[BOLT, SHOCK])
        .battlefield(P0, &[WHITE, WHITE, WHITE, WHITE, WALKER, BEARS])
        .hand(P0, &[COMEUPPANCE])
        .battlefield(P1, &[RED, RED])
        .hand(P1, &[BOLT, SHOCK])
        .actions(&[
            ME.casts(COMEUPPANCE),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(WALKER),
            Resolve,
            ME.controls(WALKER, 1),
            THEM.life(17),
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(17),
        ]),
    Scenario::new("Comeuppance does not prevent damage from your own spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[WHITE, WHITE, WHITE, WHITE, RED])
        .hand(P0, &[COMEUPPANCE, BOLT])
        .actions(&[
            ME.casts(COMEUPPANCE),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            ME.life(17),
        ]),
    Scenario::new("Comeuppance deals nothing for damage that can't be prevented")
        .interaction(&[SHOCK, PUNK])
        .battlefield(P0, &[WHITE; 4])
        .hand(P0, &[COMEUPPANCE])
        .battlefield(P1, &[RED, PUNK])
        .hand(P1, &[SHOCK])
        .actions(&[
            ME.casts(COMEUPPANCE),
            Resolve,
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            ME.life(18),
            THEM.life(20),
        ]),
];
