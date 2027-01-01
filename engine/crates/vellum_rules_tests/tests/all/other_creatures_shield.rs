//! "Prevent all damage that other creatures would deal this turn": one shield about every creature
//! but the source of the ability, read as damage would be dealt (see CR 611.2c). It leaves out that
//! one object, so the same card is one of the others once it has left and come back (see CR 400.7).
//! `XMage` and Forge know the creature by its card instead, so neither can confirm that case.

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const PING: Ability = Ability::activated(Cost::NONE)
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1));

const fn prevent_all_by(whose: Objects) -> Effect {
    Effect::Damage(DamageInstruction::PreventDamage {
        to: Recipients::Permanents(whose),
        prevention: Prevention::All,
        from: None,
        side: PreventSide::By,
        combat_only: false,
        then: None,
    })
}

/// It can prevent the damage of the others, deal damage itself, and prevent the damage of lands and
/// then of creatures by two instructions of one ability.
static WARDEN: CardDef = card(
    "Test Warden",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::activated(Cost::NONE)
                .effect(&prevent_all_by(Objects::Other(&permanents(creature())))),
            PING,
            Ability::activated(Cost::NONE).effect(&Effect::Sequence(&[
                prevent_all_by(permanents(land())),
                prevent_all_by(permanents(creature())),
            ])),
        ])],
);
static SNIPER: CardDef = card(
    "Test Sniper",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[PING])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &WARDEN, &SNIPER]);
const DECK: &Decklist = &[(30, LAND.name), (2, WARDEN.name), (2, SNIPER.name)];

fn activate(g: &mut Game, slot: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(ability)),
    });
}

/// The opponent's life after `slot` deals 1 damage to them with the ability at `ability`.
fn life_after(g: &mut Game, slot: Slot, ability: u8) -> i64 {
    activate(g, slot, ability);
    g.pick(Opt::Player(g.them));
    g.pass_both();
    i64::from(g.s.player(g.them).life())
}

#[test]
fn a_shield_about_other_creatures_leaves_out_one_object() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let warden = g.give(me, WARDEN.name, Zone::Battlefield);
    let second = g.give(me, WARDEN.name, Zone::Battlefield);
    activate(&mut g, warden, 0);
    g.pass_both();
    let late = g.give(me, SNIPER.name, Zone::Battlefield);
    assert_eq!(life_after(&mut g, warden, 1), 19, "the source itself");
    assert_eq!(life_after(&mut g, second, 1), 19, "another of that name");
    assert_eq!(life_after(&mut g, late, 0), 19, "one that arrived later");

    let before = g.s.object_ref(warden);
    for zone in [Zone::Graveyard, Zone::Battlefield] {
        let mut sink = Sink::off();
        g.s.move_object(&mut sink, warden, zone, Place::Top)
            .unwrap();
    }
    assert_ne!(g.s.object_ref(warden), before);
    assert_eq!(life_after(&mut g, warden, 1), 19, "the source come back");
    assert_eq!(life_after(&mut g, late, 0), 19, "the shield is still there");
    assert_eq!(i64::from(g.s.player(them).life()), 19);
}

/// Each instruction of one ability makes a shield about the permanents that it names itself, not
/// about those that the ability's first prevention instruction names.
#[test]
fn a_shield_covers_what_its_own_instruction_names() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let warden = g.give(me, WARDEN.name, Zone::Battlefield);
    let sniper = g.give(me, SNIPER.name, Zone::Battlefield);
    assert_eq!(life_after(&mut g, sniper, 0), 19, "before any shield");
    activate(&mut g, warden, 2);
    g.pass_both();
    assert_eq!(life_after(&mut g, sniper, 0), 19, "creatures are second");
}
