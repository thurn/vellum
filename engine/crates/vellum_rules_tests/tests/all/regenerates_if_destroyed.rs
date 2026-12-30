//! "If this creature would be destroyed, regenerate it." ([`Rewrite::Regenerate`],
//! [CR 701.19b]): "If the effect of a static ability regenerates a permanent, it replaces
//! destruction with an alternate effect each time that permanent would be destroyed." No shield is
//! made or used up.
//!
//! [`Rewrite::Regenerate`]: vellum_card::Rewrite::Regenerate
//! [CR 701.19b]: https://yawgatog.com/resources/magic-rules/#R70119b

use vellum_card::prelude::card;
use vellum_card::{
    Keywords, Regeneration, Replacement, Subtype, SubtypeWords, Subtypes, TargetSpec,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use super::events::with_game;
use super::shield_counters::REMOVAL;
use crate::facade::actions::destroy::destroy_all;
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::state::{Continuous, CounterKind, Duration, LayerChange, Zone};
use crate::facade::table::Capability;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, TurnStep, apply,
};

const fn creature(power: i8, toughness: i8, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

static TROLL: CardDef = card(
    "Test Troll",
    &[creature(
        5,
        5,
        &[Ability::replacing(&Replacement::regenerates_if_destroyed())],
    )],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2, &[])]);
static GIANT: CardDef = card("Test Giant", &[creature(6, 6, &[])]);
static ASSASSIN: CardDef = card(
    "Test Assassin",
    &[Face {
        keywords: Keywords::DEATHTOUCH,
        ..creature(1, 1, &[])
    }],
);
/// "Enchant creature. Umbra armor."
static UMBRA: CardDef = card(
    "Test Umbra",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        has_mana_cost: true,
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::umbra_armor(),
        ],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &TROLL, &BEAR, &GIANT, &ASSASSIN, &UMBRA, &REMOVAL]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, TROLL.name),
    (2, BEAR.name),
    (2, GIANT.name),
    (1, ASSASSIN.name),
    (1, UMBRA.name),
    (2, REMOVAL.name),
];

/// A game in which the other player controls a Test Troll, and its slot.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let troll = g.give(g.them, TROLL.name, Zone::Battlefield);
    g.current();
    (g, troll)
}

/// Destroys the permanents in `slots` together, as an effect does.
fn destroy(g: &mut Game, slots: &[Slot], regeneration: Regeneration) {
    let source = slots[0];
    // The test may have put permanents onto the battlefield directly.
    g.current();
    with_game(&g.t, &mut g.s, &mut g.x, source, |game, _| {
        let permanents = game.state().permanents_in(slots.iter().copied().collect());
        destroy_all(game, permanents, regeneration).unwrap();
    });
}

/// Starts `change` on the creature in `slot` until end of turn.
fn change(g: &mut Game, slot: Slot, change: LayerChange) {
    let permanent = g.s.permanent_at(slot).unwrap();
    with_game(&g.t, &mut g.s, &mut g.x, slot, |game, resolution| {
        let effect = Continuous::Layer(permanent, change);
        continuous::start(game, resolution, effect, Duration::EndOfTurn).unwrap();
    });
}

fn mark_damage(g: &mut Game, slot: Slot, amount: u8) {
    g.current();
    let permanent = g.s.permanent_at(slot).unwrap();
    let _ = g.s.mark_damage(permanent.into(), permanent, amount, false);
}

/// The Troll is on the battlefield, tapped and undamaged.
fn regenerated(g: &Game, troll: Slot) -> bool {
    let o = g.s.object(troll);
    o.zone() == Zone::Battlefield && o.is_tapped() && o.damage() == 0
}

#[test]
fn only_a_game_with_the_ability_looks_for_it() {
    const PLAIN: &Decklist = &[(40, LAND.name), (4, BEAR.name)];
    let (g, _) = game();
    assert!(g.t.can(Capability::ReplacesDestruction));
    let g = Game::with(&CARDS, PLAIN, Profile::EXACT);
    assert!(!g.t.can(Capability::ReplacesDestruction));
}

/// It is saved every time, also once it is tapped, and what is on it stays.
#[test]
fn it_regenerates_each_time_it_would_be_destroyed() {
    let (mut g, troll) = game();
    g.s.board()
        .set_counters(troll, CounterKind::PlusOne, 1)
        .unwrap();
    for _ in 0..3 {
        mark_damage(&mut g, troll, 2);
        destroy(&mut g, &[troll], Regeneration::Allowed);
        assert!(regenerated(&g, troll));
    }
    // Its holder is asked at every priority, so the game does not go on to the next turn.
    g.give(g.me, REMOVAL.name, Zone::Hand);
    for _ in 0..2 {
        mark_damage(&mut g, troll, 6);
        g.decide();
        assert!(regenerated(&g, troll));
    }
    assert_eq!(g.s.counters_of(troll, CounterKind::PlusOne), 1);
}

#[test]
fn a_destruction_of_every_creature_leaves_it() {
    let (mut g, troll) = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    destroy(&mut g, &[troll, bear], Regeneration::Allowed);
    assert!(regenerated(&g, troll));
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
}

/// A creature that regenerates is removed from combat (see CR 701.19b), after lethal damage and
/// after damage from a source with deathtouch alike.
#[test]
fn it_survives_combat_and_leaves_it() {
    for attacker in [GIANT.name, ASSASSIN.name] {
        let (mut g, troll) = game();
        let attacker = g.give(g.me, attacker, Zone::Battlefield);
        // Its holder is asked at every priority, so the game stops as soon as damage is dealt.
        g.give(g.me, REMOVAL.name, Zone::Hand);
        g.current();
        g.at(g.me, TurnStep::BeginningOfCombat);
        let (mut declared, mut blocked) = (false, false);
        while g.s.turn().step() <= TurnStep::CombatDamage {
            let d = g.decide();
            match d.kind {
                DecisionKind::Attacker if !declared => {
                    declared = true;
                    g.pick(Opt::attack(attacker));
                }
                DecisionKind::Blocker if !blocked => {
                    blocked = true;
                    g.pick(Opt::Block(troll));
                }
                DecisionKind::Attacker | DecisionKind::Blocker => g.pick(Opt::Done),
                _ => g.choose(Choice(0)),
            }
        }
        assert!(blocked && regenerated(&g, troll));
        assert!(!g.s.object(troll).is_blocking());
    }
}

/// "It can't be regenerated", toughness 0 and the loss of its abilities each leave nothing to
/// save it.
#[test]
fn what_the_ability_does_not_replace() {
    let (mut g, troll) = game();
    destroy(&mut g, &[troll], Regeneration::Forbidden);
    assert_eq!(g.s.object(troll).zone(), Zone::Graveyard);

    let (mut g, troll) = game();
    change(&mut g, troll, LayerChange::ModifyPt(-5, -5));
    g.decide();
    assert_eq!(g.s.object(troll).zone(), Zone::Graveyard);

    let (mut g, troll) = game();
    change(&mut g, troll, LayerChange::LoseAllAbilities);
    destroy(&mut g, &[troll], Regeneration::Allowed);
    assert_eq!(g.s.object(troll).zone(), Zone::Graveyard);
}

/// "Creatures destroyed this way can't be regenerated" stops it while it is a creature, and not
/// once it has stopped being one.
#[test]
fn a_ban_for_creatures_reads_what_the_permanent_is() {
    let (mut g, troll) = game();
    destroy(&mut g, &[troll], Regeneration::ForbiddenToCreatures);
    assert_eq!(g.s.object(troll).zone(), Zone::Graveyard);

    let (mut g, troll) = game();
    change(&mut g, troll, LayerChange::AddTypes(Types::ARTIFACT));
    change(&mut g, troll, LayerChange::RemoveTypes(Types::CREATURE));
    destroy(&mut g, &[troll], Regeneration::ForbiddenToCreatures);
    assert!(regenerated(&g, troll));
}

/// A regeneration shield would do the same, so nothing is asked and the shield is kept.
#[test]
fn a_regeneration_shield_is_kept() {
    let (mut g, troll) = game();
    let permanent = g.s.permanent_at(troll).unwrap();
    with_game(&g.t, &mut g.s, &mut g.x, troll, |game, resolution| {
        let shield = Continuous::Regeneration(permanent, None);
        continuous::start(game, resolution, shield, Duration::EndOfTurn).unwrap();
    });
    destroy(&mut g, &[troll], Regeneration::Allowed);
    assert!(regenerated(&g, troll));
    assert!(g.s.is_shielded(permanent));
}

/// Umbra armor on it is another effect that would replace its destruction, so its controller chooses
/// (see CR 616.1).
#[test]
fn its_controller_chooses_between_it_and_umbra_armor() {
    for regenerates in [false, true] {
        let (mut g, troll) = game();
        let umbra = g.give(g.them, UMBRA.name, Zone::Battlefield);
        g.s.board().attach(umbra, troll);
        let removal = g.give(g.me, REMOVAL.name, Zone::Hand);
        g.pick(cast(removal));
        if g.current().kind != DecisionKind::Priority {
            g.pick_object(troll);
        }
        let d = loop {
            let d = g.decide();
            if d.kind != DecisionKind::Priority {
                break d;
            }
            let pass = index_of(&d, Opt::Pass).unwrap();
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, pass);
        };
        assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, g.them));
        let answer = if regenerates {
            Opt::Done
        } else {
            Opt::Object(umbra)
        };
        let answer = index_of(&d, answer).unwrap();
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, answer);
        assert_eq!(g.s.object(troll).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(troll).is_tapped(), regenerates);
        assert_eq!(g.s.object(umbra).on_battlefield(), regenerates);
    }
}

/// "{0}: This creature can't be regenerated this turn." (see CR 701.19c): its own ability and a
/// shield do nothing until the turn ends.
#[test]
fn it_may_say_that_it_cant_be_regenerated() {
    use vellum_card::{
        Cost, Duration as Lasts, Effect, Governed, Objects, Players, RuleChange, When,
    };
    const BAN: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::Regenerate(Objects::This),
        when: When::Never,
    };
    static KNIGHT: CardDef = card(
        "Test Knight",
        &[creature(
            2,
            2,
            &[
                Ability::replacing(&Replacement::regenerates_if_destroyed()),
                Ability::activated(Cost::NONE)
                    .effect(&Effect::ChangeRule {
                        rule: &BAN,
                        duration: Lasts::EndOfTurn,
                    })
                    .opponents_only(),
            ],
        )],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &KNIGHT]);
    const DECK: &Decklist = &[(30, LAND.name), (2, KNIGHT.name)];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let knights = [(); 2].map(|()| g.give(g.them, KNIGHT.name, Zone::Battlefield));
    g.current();
    g.pick(Opt::Activate {
        slot: knights[0],
        ability: crate::facade::card::ObjectAbility::own(1),
    });
    g.pass_both();
    destroy(&mut g, &knights, Regeneration::Allowed);
    assert_eq!(g.s.object(knights[0]).zone(), Zone::Graveyard);
    assert!(regenerated(&g, knights[1]));
}

/// The rules find the ban only among the effects in force, so a static ability may not say it.
#[test]
fn a_static_ability_that_bans_regeneration_is_refused() {
    use vellum_card::{Governed, Objects, Players, RuleChange, When};
    static CURSED: CardDef = card(
        "Test Cursed",
        &[creature(
            2,
            2,
            &[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Regenerate(Objects::This),
                when: When::Never,
            })],
        )],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &CURSED]);
    const DECK: &Decklist = &[(30, LAND.name), (2, CURSED.name)];
    let refused = crate::facade::GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        [DECK, DECK],
    );
    assert!(refused.is_err());
}
