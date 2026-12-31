//! "The next time a source of your choice would deal damage to you this turn, prevent that damage. If
//! damage is prevented this way, this deals that much damage to that source's controller"
//! ([`vellum_card::effect::build::prevent_next_to_you_and_damage_controller`]): the source is chosen
//! as the spell resolves, and the spell deals the damage right after the shield prevents some
//! ([CR 615.5]): "The prevention takes place at the time the original event would have happened; the
//! rest of the effect takes place immediately afterward."
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::names;

pub const PALM: &str = names::DEFLECTING_PALM;
const BOLT: &str = names::LIGHTNING_BOLT;
const DROMOKA: &str = names::DROMOKAS_COMMAND;
const FOREST: &str = names::FOREST;
const SHOCK: &str = names::SHOCK;
const FIRE: &str = names::FIRE_ICE;
/// The half of the card that is on the stack.
const FIRE_HALF: &str = "Fire";
const FURNACE: &str = names::FURNACE_OF_RATH;
const FANATIC: &str = names::MOGG_FANATIC;
const PUNK: &str = names::SPIDER_PUNK;
const THEFT: &str = names::TURN_AGAINST;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const TWICE: &str = names::FENCING_ACE;
const RED: &str = names::MOUNTAIN;
const WHITE: &str = names::PLAINS;

/// P0 casts Deflecting Palm and chooses `source` as it resolves.
const fn palms(source: &'static str) -> [Action; 3] {
    [ME.casts(PALM), Resolve, ME.picks(source)]
}

/// P1 casts `spell` at P0, who has passed priority.
const fn shoots_me(spell: &'static str) -> [Action; 3] {
    [ME.passes(), THEM.casts(spell), THEM.targets_player(ME)]
}

pub const DEALT_TO_ITS_CONTROLLER: &[Scenario] = &[
    // The stack is empty after the Bolt: the damage it is dealt back used no ability.
    Scenario::new("Deflecting Palm prevents a chosen spell's damage and deals it at once")
        .interaction(&[BOLT])
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED])
        .hand(P1, &[BOLT])
        .actions(&[
            shoots_me(BOLT)[0],
            shoots_me(BOLT)[1],
            shoots_me(BOLT)[2],
            palms(BOLT)[0],
            palms(BOLT)[1],
            palms(BOLT)[2],
            Resolve,
            ME.life(20),
            THEM.life(17),
            stack(0),
        ]),
    // The Command's shield is against the Palm spell, which has left the stack by the time it deals
    // the damage it prevented.
    Scenario::new("Dromoka's Command prevents the damage a resolved Deflecting Palm deals later")
        .interaction(&[DROMOKA])
        .battlefield(P0, &[FOREST, WHITE, BEARS])
        .hand(P0, &[DROMOKA])
        .battlefield(P1, &[RED, WHITE])
        .hand(P1, &[PALM])
        .actions(&[
            ME.passes(),
            THEM.casts(PALM),
            ME.casts(DROMOKA),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            Resolve,
            Resolve,
            THEM.picks(BEARS),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(20),
        ]),
    Scenario::new("Deflecting Palm prevents one attacker's damage and not another's")
        .interaction(&[GIANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            palms(GIANT)[0],
            palms(GIANT)[1],
            palms(GIANT)[2],
            THEM.attacks_with(BEARS),
            THEM.attacks_with(GIANT),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            THEM.life(17),
        ]),
    // Nothing is prevented, so nothing is dealt.
    Scenario::new("Deflecting Palm does nothing about a source that was not chosen")
        .interaction(&[SHOCK])
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED, BEARS])
        .hand(P1, &[SHOCK])
        .actions(&[
            palms(BEARS)[0],
            palms(BEARS)[1],
            palms(BEARS)[2],
            shoots_me(SHOCK)[1],
            shoots_me(SHOCK)[2],
            ME.life(18),
            THEM.life(20),
        ]),
    Scenario::new("Deflecting Palm deals nothing for damage that can't be prevented")
        .interaction(&[SHOCK, PUNK])
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED, PUNK])
        .hand(P1, &[SHOCK])
        .actions(&[
            shoots_me(SHOCK)[0],
            shoots_me(SHOCK)[1],
            shoots_me(SHOCK)[2],
            palms(SHOCK)[0],
            palms(SHOCK)[1],
            palms(SHOCK)[2],
            Resolve,
            ME.life(18),
            THEM.life(20),
        ]),
    // One of Fire's two damage is dealt to P0 and the other kills the Fanatic.
    Scenario::new("Deflecting Palm deals only the part of divided damage that it prevented")
        .interaction(&[FIRE, FANATIC])
        .battlefield(P0, &[RED, WHITE, FANATIC])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED, RED])
        .hand(P1, &[FIRE])
        .actions(&[
            ME.passes(),
            THEM.casts(FIRE),
            THEM.target_count(2),
            THEM.targets_player(ME),
            THEM.targets(FANATIC),
            palms(FIRE)[0],
            palms(FIRE)[1],
            ME.picks(FIRE_HALF),
            Resolve,
            ME.life(20),
            THEM.life(19),
            ME.has(Zone::Graveyard, FANATIC, 1),
        ]),
    // The first strike uses up one shield and the regular damage uses up the other.
    Scenario::new("Two Deflecting Palms each prevent one hit of a double striker")
        .interaction(&[TWICE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[RED, WHITE, RED, WHITE])
        .hand(P0, &[PALM, PALM])
        .battlefield(P1, &[TWICE])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            palms(TWICE)[0],
            palms(TWICE)[1],
            palms(TWICE)[2],
            palms(TWICE)[0],
            palms(TWICE)[1],
            palms(TWICE)[2],
            THEM.attacks_with(TWICE),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(18),
        ]),
    Scenario::new("One Deflecting Palm prevents only the first hit of a double striker")
        .interaction(&[TWICE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[TWICE])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            palms(TWICE)[0],
            palms(TWICE)[1],
            palms(TWICE)[2],
            THEM.attacks_with(TWICE),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(19),
            THEM.life(19),
        ]),
    // P0 chooses a creature of their own. P1 takes it, and controls it as it deals its damage.
    Scenario::new("Deflecting Palm damages the player who stole the chosen source")
        .interaction(&[FANATIC, THEFT])
        .battlefield(P0, &[RED, WHITE, FANATIC])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED, RED, RED, RED, RED])
        .hand(P1, &[THEFT])
        .actions(&[
            palms(FANATIC)[0],
            palms(FANATIC)[1],
            palms(FANATIC)[2],
            ME.passes(),
            THEM.casts(THEFT),
            Resolve,
            ME.passes(),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            ME.life(20),
            THEM.life(19),
        ]),
    // The Fanatic was chosen as a spell. It then was sacrificed to deal its damage.
    Scenario::new("Deflecting Palm follows a permanent spell to the permanent it becomes")
        .interaction(&[FANATIC])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED])
        .hand(P1, &[FANATIC])
        .actions(&[
            THEM.casts(FANATIC),
            palms(FANATIC)[0],
            palms(FANATIC)[1],
            palms(FANATIC)[2],
            Resolve,
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            Resolve,
            THEM.has(Zone::Graveyard, FANATIC, 1),
            ME.life(20),
            THEM.life(19),
        ]),
    // P0 has the Shock's two damage doubled and then prevents four. The Furnace doubles what
    // Deflecting Palm deals too.
    Scenario::new("The player Deflecting Palm protects may have the damage doubled first")
        .interaction(&[SHOCK, FURNACE])
        .battlefield(P0, &[RED, WHITE, FURNACE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED])
        .hand(P1, &[SHOCK])
        .actions(&[
            shoots_me(SHOCK)[0],
            shoots_me(SHOCK)[1],
            shoots_me(SHOCK)[2],
            palms(SHOCK)[0],
            palms(SHOCK)[1],
            palms(SHOCK)[2],
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, FURNACE),
            ME.life(20),
            THEM.life(12),
        ]),
    // The second Deflecting Palm does what the first does, so P0 is not asked which applies.
    Scenario::new("Two Deflecting Palms for one spell are used one at a time without a question")
        .interaction(&[BOLT])
        .battlefield(P0, &[RED, WHITE, RED, WHITE])
        .hand(P0, &[PALM, PALM])
        .battlefield(P1, &[RED])
        .hand(P1, &[BOLT])
        .actions(&[
            shoots_me(BOLT)[0],
            shoots_me(BOLT)[1],
            shoots_me(BOLT)[2],
            palms(BOLT)[0],
            palms(BOLT)[1],
            palms(BOLT)[2],
            palms(BOLT)[0],
            palms(BOLT)[1],
            palms(BOLT)[2],
            Resolve,
            ME.life(20),
            THEM.life(17),
        ]),
    // P0's shield still refers to the spell that made it, so P1 can choose that spell once it has left
    // the stack (see CR 609.7a). The Bolt's damage goes to P1, whose shield sends it back to P0.
    Scenario::new("Deflecting Palm can be chosen as a source by another Deflecting Palm")
        .interaction(&[BOLT])
        .battlefield(P0, &[RED, WHITE])
        .hand(P0, &[PALM])
        .battlefield(P1, &[RED, RED, WHITE])
        .hand(P1, &[BOLT, PALM])
        .actions(&[
            shoots_me(BOLT)[0],
            shoots_me(BOLT)[1],
            shoots_me(BOLT)[2],
            THEM.passes(),
            palms(BOLT)[0],
            palms(BOLT)[1],
            palms(BOLT)[2],
            THEM.casts(PALM),
            Resolve,
            THEM.picks(PALM),
            Resolve,
            ME.life(17),
            THEM.life(20),
        ]),
];
