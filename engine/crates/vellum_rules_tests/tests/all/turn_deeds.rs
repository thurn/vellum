//! Static rule changes for `Players::OpponentsWho(TurnDeed)` and `RuleKind::PlayerCantAttack`:
//! "Each opponent who cast a spell this turn can't attack with creatures." and "Each opponent who
//! attacked with a creature this turn can't cast spells." (see CR 508.1c, CR 508.1d, CR 508.4,
//! CR 601.2).

use vellum_card::effect::build::{counter, exchange_control, gain_life, permanents, target, you};
use vellum_card::prelude::{
    Cost, Filter, Governed, Keywords, LayerSpec, Modification, Objects, Players, RuleChange,
    TargetSpec, TurnDeed, When, card,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, ManaCost, ObjectAbility, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{RuleKind, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Layout, Opt, Profile,
    Replay, Scratch, State, Step, TurnStep, apply, next,
};

const fn creature_filter() -> Filter {
    Filter::Types(Types::CREATURE)
}

static ARBITER: CardDef = card(
    "Test Arbiter",
    &[Face {
        types: Types::CREATURE,
        power: Some(5),
        toughness: Some(6),
        keywords: Keywords::FLYING,
        abilities: &[
            Ability::rule_change(&RuleChange {
                players: Players::OpponentsWho(TurnDeed::CastASpell),
                what: Governed::Attack(permanents(creature_filter())),
                when: When::Never,
            }),
            Ability::rule_change(&RuleChange {
                players: Players::OpponentsWho(TurnDeed::AttackedWithACreature),
                what: Governed::CastSpells(Filter::Any),
                when: When::Never,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static INSTANT: CardDef = card(
    "Test Instant",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static COUNTER: CardDef = card(
    "Test Counter",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static WALKER: CardDef = card(
    "Test Walker",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::PLANESWALKER)
        .loyalty(3)],
);

static MUST_ATTACK: CardDef = card(
    "Test Reckless",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ACTIVATED: CardDef = card(
    "Test Gadget",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BLANKER: CardDef = card(
    "Test Blanker",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_filter()),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static STEALER: CardDef = card(
    "Test Stealer",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_filter()),
                TargetSpec::permanent(creature_filter()),
            ])
            .effect(&exchange_control(
                target(),
                Objects::Target(vellum_card::SpecIx::new(1)),
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ARBITER,
    &BEAR,
    &INSTANT,
    &COUNTER,
    &WALKER,
    &MUST_ATTACK,
    &ACTIVATED,
    &BLANKER,
    &STEALER,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, ARBITER.name),
    (4, BEAR.name),
    (4, INSTANT.name),
    (2, COUNTER.name),
    (2, WALKER.name),
    (2, MUST_ATTACK.name),
    (2, ACTIVATED.name),
    (1, BLANKER.name),
    (1, STEALER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

fn find_opt(d: &crate::facade::Decision, opt: Opt) -> Option<Choice> {
    (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| d.candidates.option(c) == Some(opt))
}

/// Moves to `active`'s declare-attackers step (passing through beginning of combat) and returns
/// whether `attacker` is offered as an attacker.
fn can_declare_attacker(active: Seat, attacker: Slot, g: &mut Game) -> bool {
    g.at(active, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Attacker => {
                return find_opt(&d, Opt::attack(attacker)).is_some();
            }
            DecisionKind::Priority if g.s.turn().step() != TurnStep::BeginningOfCombat => {
                return false;
            }
            _ => g.choose(Choice(0)),
        }
    }
}

/// Casts `spell` from `caster`'s hand during `caster`'s precombat main phase and resolves it.
fn cast_and_resolve(g: &mut Game, spell: Slot) {
    g.pick(cast(spell));
    resolve_all(&g.t, &mut g.s, &mut g.x);
}

#[test]
fn controller_own_turn_is_unaffected() {
    let mut g = game();
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let instant1 = g.give(g.me, INSTANT.name, Zone::Hand);
    let bear_in_hand = g.give(g.me, BEAR.name, Zone::Hand);
    refresh(&mut g);

    g.main(g.me);
    cast_and_resolve(&mut g, instant1);
    assert!(
        can_declare_attacker(g.me, bear, &mut g),
        "controller can still attack after casting a spell"
    );
    g.pick(Opt::attack(bear));
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        if d.kind == DecisionKind::Attacker {
            g.pick(Opt::Done);
        } else {
            g.choose(Choice(0));
        }
    }
    assert!(
        g.offers_cast(bear_in_hand),
        "controller can still cast spells after attacking"
    );
}

#[test]
fn opponent_who_cast_cannot_attack_even_if_arbiter_entered_later_and_can_when_it_leaves() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    g.main(g.them);
    cast_and_resolve(&mut g, instant);

    // Arbiter enters after the opponent already cast a spell this turn.
    let arbiter = g.give(g.me, ARBITER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(
        !can_declare_attacker(g.them, bear, &mut g),
        "spell cast before Arbiter entered still counts: player_cant_attack={:?} rules_for_them={:?} restricting={:?}",
        g.t.rules_of(RuleKind::PlayerCantAttack),
        g.s.rules_for(g.them),
        g.t.rules_restricting_attacks(),
    );

    // Arbiter leaves the battlefield: the ban ends at once.
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        arbiter,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    refresh(&mut g);
    assert!(
        can_declare_attacker(g.them, bear, &mut g),
        "removing Arbiter lifts the ban immediately"
    );
}

#[test]
fn countered_spell_still_counts_as_cast() {
    let mut g = game();
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    g.give(g.them, ACTIVATED.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    let counter_spell = g.give(g.me, COUNTER.name, Zone::Hand);
    refresh(&mut g);

    g.main(g.them);
    g.pick(cast(instant));
    if g.current().player == g.them {
        g.pick(Opt::Pass);
    }
    let d = g.decide();
    assert_eq!(d.player, g.me, "opponent gets priority to counter");
    g.pick(cast(counter_spell));
    resolve_all(&g.t, &mut g.s, &mut g.x);

    assert!(
        !can_declare_attacker(g.them, bear, &mut g),
        "a countered spell was still cast this turn"
    );
}

#[test]
fn opponent_who_attacked_cannot_cast_but_can_play_lands_and_activate_abilities() {
    let mut g = game();
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let land = g.give(g.them, LAND.name, Zone::Hand);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    let gadget = g.give(g.them, ACTIVATED.name, Zone::Battlefield);
    refresh(&mut g);

    assert!(can_declare_attacker(g.them, bear, &mut g));
    g.pick(Opt::attack(bear));
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        if d.kind == DecisionKind::Attacker {
            g.pick(Opt::Done);
        } else {
            g.choose(Choice(0));
        }
    }

    assert!(
        !g.offers_cast(instant),
        "cannot cast spells after attacking"
    );
    let d = g.current();
    assert!(
        find_opt(&d, Opt::PlayLand(land)).is_some(),
        "playing lands stays allowed"
    );
    assert!(
        find_opt(
            &d,
            Opt::Activate {
                slot: gadget,
                ability: ObjectAbility::own(0),
            }
        )
        .is_some(),
        "activating abilities stays allowed"
    );

    // Advance naturally to the next turn: bans reset when the turn ends.
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    g.main(g.them);
    assert!(g.offers_cast(instant), "ban ends when the turn ends");
}

#[test]
fn attacking_a_planeswalker_counts_as_attacking_with_a_creature() {
    let mut g = game();
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    refresh(&mut g);

    assert!(can_declare_attacker(g.them, bear, &mut g));
    g.pick(Opt::attack(bear));
    g.pick(Opt::Defender(Some(walker)));
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        if d.kind == DecisionKind::Attacker {
            g.pick(Opt::Done);
        } else {
            g.choose(Choice(0));
        }
    }
    assert!(
        !g.offers_cast(instant),
        "attacking a planeswalker still counts as attacking with a creature"
    );
}

#[test]
fn must_attack_loses_to_cant_attack() {
    let mut g = game();
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    let reckless = g.give(g.them, MUST_ATTACK.name, Zone::Battlefield);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    refresh(&mut g);

    g.main(g.them);
    cast_and_resolve(&mut g, instant);
    assert!(
        !can_declare_attacker(g.them, reckless, &mut g),
        "CR 508.1d: can't attack beats attacks if able"
    );
}

#[test]
fn losing_abilities_or_changing_control_or_two_arbiters() {
    // Losing abilities lifts the ban.
    let mut g = game();
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    g.give(g.them, ACTIVATED.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    refresh(&mut g);

    g.main(g.them);
    cast_and_resolve(&mut g, instant);
    assert!(!can_declare_attacker(g.them, bear, &mut g));

    g.give(g.me, BLANKER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(
        can_declare_attacker(g.them, bear, &mut g),
        "Arbiter that lost its abilities imposes no ban"
    );

    // Opponent taking control of Arbiter lifts the ban on them.
    let mut g = game();
    let arbiter = g.give(g.me, ARBITER.name, Zone::Battlefield);
    g.give(g.them, ACTIVATED.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let bear2 = g.give(g.them, BEAR.name, Zone::Battlefield);
    let stealer = g.give(g.them, STEALER.name, Zone::Hand);
    refresh(&mut g);

    g.main(g.them);
    g.pick(cast(stealer));
    g.pick_object(arbiter);
    g.pick_object(bear);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(
        can_declare_attacker(g.them, bear2, &mut g),
        "taking control of Arbiter makes its controller unaffected"
    );

    // Two Arbiters: removing one keeps the ban in force.
    let mut g = game();
    let a1 = g.give(g.me, ARBITER.name, Zone::Battlefield);
    g.give(g.me, ARBITER.name, Zone::Battlefield);
    g.give(g.them, ACTIVATED.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let instant = g.give(g.them, INSTANT.name, Zone::Hand);
    refresh(&mut g);

    g.main(g.them);
    cast_and_resolve(&mut g, instant);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        a1,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    refresh(&mut g);
    assert!(
        !can_declare_attacker(g.them, bear, &mut g),
        "second Arbiter still enforces the ban"
    );
}

#[test]
fn three_player_game_bans_only_the_opponent_who_acted() {
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &[]).unwrap();
    let mut s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
    let mut x = Scratch::<Large>::new();
    // Advance past play/draw and mulligans.
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended early");
        };
        if d.kind == DecisionKind::Priority {
            break;
        }
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    let p0 = s.turn().active();
    let p1 = s.next_player(p0);
    let p2 = s.next_player(p1);

    let give =
        |s: &mut State<Large>, player: Seat, name: &str, zone: Zone| -> <Large as Layout>::Slot {
            let slot = *s
                .library(player)
                .iter()
                .find(|&&slot| s.definition_name(&t, slot) == name)
                .unwrap();
            s.move_object(
                &mut crate::facade::replacement::event::Sink::off(),
                slot,
                zone,
                Place::Top,
            )
            .unwrap();
            if zone == Zone::Battlefield {
                s.board().set_sick(slot, false);
            }
            slot
        };
    let find_large = |d: &Decision<Large>, opt: Opt<Large>| -> Option<Choice> {
        (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c) == Some(opt))
    };

    // p0 controls Arbiter; p1 and p2 are opponents.
    give(&mut s, p0, ARBITER.name, Zone::Battlefield);
    let bear1 = give(&mut s, p1, BEAR.name, Zone::Battlefield);
    let instant1 = give(&mut s, p1, INSTANT.name, Zone::Hand);
    let instant2 = give(&mut s, p2, INSTANT.name, Zone::Hand);
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut x.events).unwrap();

    // p1's combat: p1 attacks p0 with bear1.
    {
        let mut board = s.board();
        board.set_active(p1);
        board.set_step(TurnStep::BeginningOfCombat);
        board.set_priority(p1);
    }
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended early");
        };
        if d.kind == DecisionKind::Attacker {
            let pick = find_large(&d, Opt::attack(bear1)).expect("p1 can attack");
            apply(&mut s, &t, &mut x, &mut Replay, pick);
            let Step::Decide(d2) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("game ended early");
            };
            if d2.kind == DecisionKind::AttackTarget {
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
            }
            break;
        }
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }

    // In declare-attackers priority: p1 attacked so p1 cannot cast (auto-passed or not offered),
    // while p2 did not attack so p2 can still cast!
    let offers_cast_large = |d: &Decision<Large>, slot| -> bool {
        (0..d.len())
            .map(|i| Choice(i as u16))
            .any(|c| matches!(d.candidates.option(c), Some(Opt::Cast { slot: s, .. }) if s == slot))
    };
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended early");
        };
        if d.player == p1 {
            assert!(
                !offers_cast_large(&d, instant1),
                "p1 attacked this turn so p1 cannot cast spells"
            );
        }
        if d.player == p2 {
            assert!(
                offers_cast_large(&d, instant2),
                "p2 did not attack this turn so p2 can still cast spells"
            );
            break;
        }
        let pass = find_large(&d, Opt::Pass).unwrap();
        apply(&mut s, &t, &mut x, &mut Replay, pass);
    }
}
