//! Auras that act on what they enchant, with test-only cards: an end step trigger that keeps "that
//! creature" ([`Trigger::step_of_the_host`]), a ban on whoever controls the enchanted creature
//! casting creature spells, and a ban on spells targeting it. And a ban on regenerating the object
//! of a trigger.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, TurnStep};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const AURA: Face = Face {
    subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
    ..FREE.types(Types::ENCHANTMENT)
};

static DOOM: CardDef = card(
    "Test Doom Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step_of_the_host(TurnStep::End))
            .effect(&destroy(Objects::TriggeredOn)),
    ])],
);
static BRAND: CardDef = card(
    "Test Brand Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::ControllerOf(Objects::AttachedTo),
                    when: When::Never,
                    what: Governed::CastSpells(creature()),
                }
            },
        ),
    ])],
);
static SHIELD: CardDef = card(
    "Test Shield Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    when: When::Never,
                    what: Governed::CantBeTargetedBySpells {
                        objects: Objects::AttachedTo,
                        spells: Filter::Any,
                    },
                }
            },
        ),
    ])],
);
static BANE: CardDef = card(
    "Test Bane",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 3)
        .abilities(&[
            Ability::triggered(&Trigger::blocks_or_becomes_blocked_by(&creature())).effect(
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Regenerate(Objects::TriggeredOn),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ])],
);
static MEND: CardDef = card(
    "Test Mend",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])],
);
static BEAST: CardDef = card(
    "Test Beast",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
static REMOVAL: CardDef = card(
    "Test Removal",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &DOOM, &BRAND, &SHIELD, &BANE, &MEND, &BEAST, &REMOVAL,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (1, DOOM.name),
    (1, BRAND.name),
    (1, SHIELD.name),
    (1, BANE.name),
    (1, MEND.name),
    (4, BEAST.name),
    (1, REMOVAL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Answers the target question with `slot`, which the game asks only when there is a choice.
fn aim(g: &mut Game, slot: Slot) {
    if g.decide().kind == DecisionKind::Target {
        g.pick_object(slot);
    }
}

/// The starting player casts the card named `name` at `host`, and the spell resolves.
fn enchant(g: &mut Game, name: &str, host: Slot) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    aim(g, host);
    g.pass_both();
    assert_eq!(g.s.object(slot).attached_to(), Some(host));
    slot
}

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// "That creature" is the one enchanted as the ability triggered.
#[test]
fn an_end_step_trigger_keeps_the_creature_the_aura_has_left() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(them, BEAST.name, Zone::Battlefield);
    let second = g.give(them, BANE.name, Zone::Battlefield);
    let aura = enchant(&mut g, DOOM.name, first);
    // Nothing happens at the end step of the Aura's controller.
    g.at(me, TurnStep::PostcombatMain);
    g.pass_both();
    assert_eq!(g.s.turn().step(), TurnStep::End);
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    g.at(them, TurnStep::PostcombatMain);
    g.pass_both();
    assert_eq!(g.s.turn().step(), TurnStep::End);
    g.s.board().attach(aura, second);
    g.pass_both();
    assert_eq!(g.s.object(first).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(second).zone(), Zone::Battlefield);
}

/// The ban is on whoever controls the enchanted creature now.
#[test]
fn a_casting_ban_follows_the_enchanted_creature() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let host = g.give(them, BEAST.name, Zone::Battlefield);
    let mine = g.give(me, BEAST.name, Zone::Hand);
    let theirs = g.give(them, BEAST.name, Zone::Hand);
    enchant(&mut g, BRAND.name, host);
    g.main(me);
    assert!(g.offers_cast(mine), "the Aura's controller may");
    g.main(them);
    assert!(!g.offers_cast(theirs));
    g.s.board().set_controller(host, me);
    refresh(&mut g);
    g.main(them);
    assert!(g.offers_cast(theirs));
    g.main(me);
    assert!(!g.offers_cast(mine));
}

/// The Aura's controller can't target the enchanted creature with a spell either, and the ban
/// moves with the Aura.
#[test]
fn a_shielded_host_is_no_target_of_any_spell() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let host = g.give(them, BEAST.name, Zone::Battlefield);
    let removal = g.give(me, REMOVAL.name, Zone::Hand);
    let aura = enchant(&mut g, SHIELD.name, host);
    assert!(!g.offers_cast(removal), "the only creature is shielded");
    let other = g.give(them, BEAST.name, Zone::Battlefield);
    refresh(&mut g);
    g.main(me);
    assert!(g.offers_cast(removal));
    g.s.board().attach(aura, other);
    refresh(&mut g);
    g.main(me);
    g.pick(cast(removal));
    aim(&mut g, host);
    g.pass_both();
    assert_eq!(g.s.object(host).zone(), Zone::Graveyard);
}

/// "That creature can't be regenerated this turn" is said of the blocker, not of the creature with
/// the ability.
#[test]
fn a_trigger_bans_regenerating_the_creature_it_triggered_on() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bane = g.give(me, BANE.name, Zone::Battlefield);
    let blocker = g.give(them, BEAST.name, Zone::Battlefield);
    let mend = g.give(me, MEND.name, Zone::Hand);
    g.main(me);
    // Regenerate the blocker first: the ban stops the shield it already has.
    g.pick(cast(mend));
    g.pick_object(blocker);
    g.pass_both();
    while g.s.turn().step() < TurnStep::EndOfCombat {
        match g.decide().kind {
            DecisionKind::Attacker if g.s.object(bane).is_tapped() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(bane)),
            DecisionKind::Blocker => g.pick(Opt::Block(blocker)),
            DecisionKind::BlockTarget => g.pick_object(bane),
            _ => g.pick(Opt::Pass),
        }
    }
    assert_eq!(g.s.object(blocker).zone(), Zone::Graveyard);
}
