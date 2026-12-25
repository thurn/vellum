//! Damage prevented with something that follows for the amount: a creature that prevents all damage
//! to itself and has a reflexive ability trigger ([CR 603.12]), and a shield on a creature about
//! the combat damage it deals to players, which creates tokens at once ([CR 615.5]).
//!
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::{DecisionKind, FaceIx, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const VINDICATOR: &str = names::PHYREXIAN_VINDICATOR;
const RIA: &str = names::RIA_IVOR_BANE_OF_BLADEHOLD;
const BOLT: &str = names::LIGHTNING_BOLT;
const MITE: &str = "Phyrexian Mite Token";
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;

/// "If damage would be dealt to this creature, prevent that damage. When damage is prevented this
/// way, this creature deals that much damage to any other target."
const TRIGGERS_FOR_DAMAGE: &[Scenario] = &[
    Scenario::new("Phyrexian Vindicator deals the damage of a Bolt to that spell's caster")
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .interaction(&[BOLT])
        .battlefield(P1, &[VINDICATOR])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(VINDICATOR),
            Resolve,
            THEM.targets_player(ME),
            stack(1),
            ME.life(20),
            Resolve,
            ME.life(17),
            THEM.controls(VINDICATOR, 1),
        ]),
    Scenario::new("Phyrexian Vindicator can deal the prevented combat damage to a creature")
        .battlefield(P0, &[VINDICATOR])
        .battlefield(P1, &[props::FLIER.card, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VINDICATOR),
            THEM.chooses(DecisionKind::Blocker, props::FLIER.card),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(props::FLIER.card, 0),
            ME.controls(VINDICATOR, 1),
        ]),
    Scenario::new("Stomp's damage that can't be prevented triggers nothing")
        .interaction(&[names::BONECRUSHER_GIANT])
        .hand(P0, &[names::BONECRUSHER_GIANT])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[VINDICATOR])
        .actions(&[
            ME.casts_face(names::BONECRUSHER_GIANT, FaceIx::BACK),
            ME.targets(VINDICATOR),
            Resolve,
            stack(0),
            ME.life(20),
            THEM.controls(VINDICATOR, 1),
        ]),
];

/// "At the beginning of combat on your turn, the next time target creature would deal combat
/// damage to one or more players this combat, prevent that damage. If damage is prevented this
/// way, create that many 1/1 colorless Phyrexian Mite artifact creature tokens".
const TOKENS_FOR_DAMAGE: &[Scenario] = &[
    Scenario::new("Ria Ivor makes a Mite for each combat damage of the target it prevents")
        .battlefield(P0, &[RIA, BEARS])
        .actions(&[
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.attacks_with(RIA),
            ME.attacks_with(BEARS),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            // The battle cry gives the Bears +1/+0, and only their damage is prevented.
            THEM.life(17),
            ME.controls(MITE, 3),
        ]),
    Scenario::new("Ria Ivor's shield leaves damage to a blocker alone and ends with the combat")
        .battlefield(P0, &[RIA, BEARS])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, props::FLIER.card),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(props::FLIER.card, 0),
            ME.controls(MITE, 0),
            THEM.life(20),
        ]),
    Scenario::new("Ria Ivor's shield is used up by the first of a double striker's damage")
        .interaction(&[names::ADORNED_POUNCER])
        .battlefield(P0, &[RIA, names::ADORNED_POUNCER])
        .actions(&[
            ME.targets(names::ADORNED_POUNCER),
            Resolve,
            ME.passes(),
            ME.attacks_with(names::ADORNED_POUNCER),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.controls(MITE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(VINDICATOR, TRIGGERS_FOR_DAMAGE), (RIA, TOKENS_FOR_DAMAGE)];
