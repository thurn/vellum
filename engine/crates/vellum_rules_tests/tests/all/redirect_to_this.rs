//! Damage to a target that is dealt to the permanent with the ability instead (CR 614.9), an ability
//! that only the player who granted it may activate, and damage to a creature that a player may be dealt
//! instead ([`vellum_card::Rewrite::MayBeDealtToYou`]).

use vellum_card::effect::build::{
    creature as a_creature, deal_damage_to_any_target, may_take_damage_to_creatures, modify,
    redirect_next_from_any_target_to_this, redirect_next_from_target_to_this, target, this,
};
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, DamageInstruction, DamageMatch, Duration, Effect, Face, Filter,
    Keywords, ManaCost, Modification, ObjectAbility, Objects, Players, Purpose, Recipients,
    RedirectedAmount, Rewrite, TargetKind, TargetSpec, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const CREATURE: Face = FREE.types(Types::CREATURE).power_toughness(1, 9);
const EACH_CREATURE: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: a_creature(),
};

const fn guard(name: &'static str) -> CardDef {
    const FACES: &[Face] = &[CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&redirect_next_from_target_to_this(RedirectedAmount::Fixed(
            2,
        )))])];
    card(name, FACES)
}
/// "{0}: The next 2 damage that would be dealt to target creature this turn is dealt to this
/// creature instead."
static GUARD: CardDef = guard("Test Guard");
static KEEPER: CardDef = guard("Test Keeper");
/// "Until end of turn, target creature you control gains “{0}: The next 1 damage that would be dealt
/// to target creature, planeswalker, or player this turn is dealt to this creature instead.” Only you
/// may activate this ability."
static OATH: CardDef = card(
    "Test Oath",
    &[Face {
        grants: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            ))
            .effect(&redirect_next_from_any_target_to_this(
                RedirectedAmount::Fixed(1),
            ))
            .only_granter()],
        ..FREE.types(Types::INSTANT).abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            ))])
    }],
);
/// "Gain control of target creature until end of turn."
static THEFT: CardDef = card(
    "Test Theft",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::EndOfTurn,
        ))])],
);
/// "{0}: All damage that would be dealt to you this turn by target creature is dealt to this creature
/// instead."
static STALKER: CardDef = card(
    "Test Stalker",
    &[CREATURE.abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DamageMatch {
                source: Filter::OneOf(&target()),
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            },
            rewrite: Rewrite::DealtTo(this()),
            duration: Duration::EndOfTurn,
        })])],
);
/// "Until end of turn, if damage would be dealt to any creature, you may have that damage dealt to you
/// instead."
static BLOOD: CardDef = card(
    "Test Blood",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&may_take_damage_to_creatures())])],
);
static BIG: CardDef = card("Test Big", &[CREATURE.power_toughness(5, 9)]);
static SMALL: CardDef = card("Test Small", &[CREATURE]);
/// "Lifelink. {0}: This creature deals 5 damage to any target."
static HEALER: CardDef = card(
    "Test Healer",
    &[CREATURE
        .keywords(Keywords::LIFELINK)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5))])],
);
/// "Deals 2 damage to each creature and each player."
static QUAKE: CardDef = card(
    "Test Quake",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(Players::EachPlayer, EACH_CREATURE),
            amount: Amount::Fixed(2),
        })])],
);
/// "Each creature deals 2 damage to target creature."
static MOB: CardDef = card(
    "Test Mob",
    &[FREE.types(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: EACH_CREATURE,
            to: &Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        }))])],
);
/// "Each creature deals 2 damage to each creature."
static BRAWL: CardDef = card(
    "Test Brawl",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: EACH_CREATURE,
                to: &Recipients::Permanents(EACH_CREATURE),
                amount: Amount::Fixed(2),
            },
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &GUARD, &KEEPER, &OATH, &THEFT, &STALKER, &BLOOD, &BIG, &SMALL, &HEALER, &QUAKE, &MOB,
    &BRAWL,
]);
const DECK: &Decklist = &[
    (22, LAND.name),
    (2, GUARD.name),
    (1, KEEPER.name),
    (2, OATH.name),
    (1, THEFT.name),
    (1, STALKER.name),
    (1, BLOOD.name),
    (4, BIG.name),
    (2, SMALL.name),
    (1, HEALER.name),
    (1, QUAKE.name),
    (1, MOB.name),
    (1, BRAWL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn arrives(g: &mut Game, player: Seat, name: &str) -> Slot {
    g.give(player, name, Zone::Battlefield)
}

/// Chooses `target`, unless it was the only one and so nothing was asked.
fn aims(g: &mut Game, target: Slot) {
    let d = g.current();
    if d.kind != DecisionKind::Target {
        return;
    }
    if object_index(&d, target).is_some() {
        g.pick_object(target);
    } else {
        g.pick(Opt::Object(target));
    }
}

/// The active player casts the spell `name`, at `target` if it has one, and it begins to resolve.
fn casts(g: &mut Game, name: &str, target: Option<Slot>) {
    let player = g.current().player;
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
    if let Some(target) = target {
        aims(g, target);
    }
    g.pass_both();
}

fn own(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn activates(g: &mut Game, slot: Slot, target: Slot) {
    g.pick(own(slot));
    aims(g, target);
    g.pass_both();
}

/// The option of the open decision that activates an ability `slot` was granted, if it is offered.
fn granted(g: &mut Game, slot: Slot) -> Option<Opt> {
    let d = g.current();
    (0..d.len()).find_map(
        |at| match d.candidates.option(crate::facade::Choice(at as u16)) {
            Some(found @ Opt::Activate { slot: on, ability })
                if on == slot && ability != ObjectAbility::own(0) =>
            {
                Some(found)
            }
            _ => None,
        },
    )
}

/// Deals `amount` noncombat damage from `source` to `to`, outside of any resolution.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
}

fn at(g: &Game, slot: Slot) -> Recipient {
    Recipient::Permanent(g.s.object_ref(slot))
}

fn damage<const N: usize>(g: &Game, slots: [Slot; N]) -> [u8; N] {
    slots.map(|slot| g.s.object(slot).damage())
}

fn moves(g: &mut Game, slot: Slot, zone: Zone) {
    g.s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
}

/// Answers the open question about `on`, whose count must be `count`.
fn answers(g: &mut Game, on: Slot, count: u16, answer: Opt) {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::MayTakeDamage);
    assert_eq!(d.prompt.count, count);
    assert!(d.about.contains(on), "{d:?}");
    g.pick(answer);
}

#[test]
fn the_amount_is_dealt_to_the_source_and_the_rest_to_the_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let guard = arrives(&mut g, me, GUARD.name);
    let covered = arrives(&mut g, them, SMALL.name);
    let source = arrives(&mut g, them, BIG.name);
    activates(&mut g, guard, covered);
    let to = at(&g, covered);
    deal(&mut g, source, to, 5);
    assert_eq!(damage(&g, [guard, covered]), [2, 3]);
    deal(&mut g, source, to, 1);
    assert_eq!(damage(&g, [guard, covered]), [2, 4], "it is used up");
}

#[test]
fn two_activations_each_have_their_amount() {
    let mut g = game();
    let me = g.me;
    let [guard, covered, source] =
        [GUARD.name, SMALL.name, BIG.name].map(|name| arrives(&mut g, me, name));
    activates(&mut g, guard, covered);
    activates(&mut g, guard, covered);
    let to = at(&g, covered);
    deal(&mut g, source, to, 3);
    assert_eq!(damage(&g, [guard, covered]), [3, 0]);
    deal(&mut g, source, to, 3);
    assert_eq!(damage(&g, [guard, covered]), [4, 2]);
}

/// A permanent that left and came back is a new object (see CR 400.7), and damage can't be redirected
/// to one that left (see CR 614.9).
#[test]
fn either_permanent_that_left_ends_it() {
    for which in 0..2 {
        let mut g = game();
        let me = g.me;
        let [guard, covered, source] =
            [GUARD.name, SMALL.name, BIG.name].map(|name| arrives(&mut g, me, name));
        activates(&mut g, guard, covered);
        let left = [guard, covered][which];
        moves(&mut g, left, Zone::Graveyard);
        moves(&mut g, left, Zone::Battlefield);
        let to = at(&g, covered);
        deal(&mut g, source, to, 2);
        assert_eq!(damage(&g, [guard, covered]), [0, 2]);
    }
}

#[test]
fn a_source_that_left_before_the_ability_resolves_redirects_nothing() {
    let mut g = game();
    let me = g.me;
    let [guard, covered, source] =
        [GUARD.name, SMALL.name, BIG.name].map(|name| arrives(&mut g, me, name));
    g.pick(own(guard));
    aims(&mut g, covered);
    moves(&mut g, guard, Zone::Graveyard);
    g.pass_both();
    let to = at(&g, covered);
    deal(&mut g, source, to, 2);
    assert_eq!(damage(&g, [covered]), [2]);
}

/// Each effect is applied once to one event (see CR 614.5), so damage that two of them send to each
/// other ends where it began.
#[test]
fn two_redirections_in_a_circle_end() {
    let mut g = game();
    let me = g.me;
    let [guard, keeper, source] =
        [GUARD.name, KEEPER.name, BIG.name].map(|name| arrives(&mut g, me, name));
    activates(&mut g, guard, keeper);
    activates(&mut g, keeper, guard);
    let to = at(&g, guard);
    deal(&mut g, source, to, 2);
    assert_eq!(damage(&g, [guard, keeper]), [2, 0]);
    let to = at(&g, guard);
    deal(&mut g, source, to, 2);
    assert_eq!(damage(&g, [guard, keeper]), [4, 0], "both are used up");
}

#[test]
fn damage_that_a_player_would_be_dealt_goes_to_the_creature_with_the_granted_ability() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bearer = arrives(&mut g, me, SMALL.name);
    let source = arrives(&mut g, them, BIG.name);
    casts(&mut g, OATH.name, Some(bearer));
    for player in [me, them] {
        let ability = granted(&mut g, bearer).expect("the caster has it");
        g.pick(ability);
        g.pick(Opt::Player(player));
        g.pass_both();
    }
    deal(&mut g, source, Recipient::Player(them), 3);
    assert_eq!(damage(&g, [bearer]), [1]);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 18));
    deal(&mut g, source, Recipient::Player(me), 3);
    assert_eq!(damage(&g, [bearer]), [2]);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (18, 18));
}

#[test]
fn only_the_player_who_granted_it_activates_it_whoever_controls_the_creature() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bearer = arrives(&mut g, me, SMALL.name);
    casts(&mut g, OATH.name, Some(bearer));
    g.main(them);
    assert_eq!(g.current().player, them);
    assert!(granted(&mut g, bearer).is_none());
    casts(&mut g, THEFT.name, Some(bearer));
    assert_eq!(g.s.controller(bearer), them);
    g.main(them);
    assert!(
        granted(&mut g, bearer).is_none(),
        "not even its new controller"
    );
    g.main(me);
    let ability = granted(&mut g, bearer).expect("the caster still may");
    g.pick(ability);
    g.pick(Opt::Player(me));
    assert_eq!(g.s.stack().last().unwrap().controller(), me);
}

/// Two players each grant it to the same creature: each may activate the one they granted.
#[test]
fn each_of_two_granters_has_one_ability() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bearer = arrives(&mut g, me, SMALL.name);
    casts(&mut g, OATH.name, Some(bearer));
    let mine = granted(&mut g, bearer).unwrap();
    g.main(them);
    casts(&mut g, THEFT.name, Some(bearer));
    g.main(them);
    casts(&mut g, OATH.name, Some(bearer));
    g.main(them);
    let theirs = granted(&mut g, bearer).expect("they granted one");
    assert_ne!(mine, theirs);
    let d = g.current();
    assert!(index_of(&d, mine).is_none());
    g.main(me);
    let d = g.current();
    assert!(index_of(&d, mine).is_some() && index_of(&d, theirs).is_none());
}

#[test]
fn all_damage_from_the_target_to_you_is_dealt_to_the_source() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [stalker, other] = [STALKER.name, SMALL.name].map(|name| arrives(&mut g, me, name));
    let source = arrives(&mut g, them, BIG.name);
    activates(&mut g, stalker, source);
    for _ in 0..2 {
        deal(&mut g, source, Recipient::Player(me), 2);
    }
    deal(&mut g, source, Recipient::Player(them), 1);
    deal(&mut g, other, Recipient::Player(me), 1);
    let to = at(&g, other);
    deal(&mut g, source, to, 1);
    assert_eq!(damage(&g, [stalker, other]), [4, 1]);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (19, 19));
    moves(&mut g, source, Zone::Graveyard);
    moves(&mut g, source, Zone::Battlefield);
    deal(&mut g, source, Recipient::Player(me), 1);
    assert_eq!(g.s.player(me).life(), 18, "it is a new object");
}

/// The question is asked for each creature, also one of an opponent's and one that arrived after the
/// spell resolved.
#[test]
fn you_are_asked_about_each_creature_before_any_damage_is_dealt() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    casts(&mut g, BLOOD.name, None);
    let mine = arrives(&mut g, me, SMALL.name);
    let theirs = arrives(&mut g, them, BIG.name);
    casts(&mut g, QUAKE.name, None);
    let mut asked = Vec::new();
    while g.current().kind == DecisionKind::YesNo {
        let d = g.current();
        assert_eq!(d.player, me);
        assert_eq!(damage(&g, [mine, theirs]), [0, 0]);
        let on = if d.about.contains(mine) { mine } else { theirs };
        asked.push(on);
        answers(&mut g, on, 2, if on == theirs { Opt::Yes } else { Opt::No });
    }
    asked.sort();
    let mut both = vec![mine, theirs];
    both.sort();
    assert_eq!(asked, both);
    assert_eq!(damage(&g, [mine, theirs]), [2, 0]);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (16, 18));
}

#[test]
fn one_question_covers_what_several_sources_deal_to_a_creature() {
    for (answer, life, dealt) in [(Opt::Yes, 14, 0), (Opt::No, 20, 6)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        casts(&mut g, BLOOD.name, None);
        let hit = arrives(&mut g, them, BIG.name);
        arrives(&mut g, me, SMALL.name);
        arrives(&mut g, me, GUARD.name);
        casts(&mut g, MOB.name, Some(hit));
        answers(&mut g, hit, 6, answer);
        assert_eq!(g.current().kind, DecisionKind::Priority);
        assert_eq!(g.s.player(me).life(), life);
        assert_eq!(damage(&g, [hit]), [dealt]);
    }
}

#[test]
fn several_sources_to_several_creatures_ask_once_for_each_creature() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    casts(&mut g, BLOOD.name, None);
    let mine = arrives(&mut g, me, SMALL.name);
    let theirs = arrives(&mut g, them, BIG.name);
    casts(&mut g, BRAWL.name, None);
    for _ in 0..2 {
        let on = if g.current().about.contains(mine) {
            mine
        } else {
            theirs
        };
        answers(&mut g, on, 4, if on == mine { Opt::Yes } else { Opt::No });
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(damage(&g, [mine, theirs]), [0, 4]);
    assert_eq!(g.s.player(me).life(), 16);
}

/// The source is the same, so its lifelink counts what the player is dealt.
#[test]
fn lifelink_counts_the_damage_you_take() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    casts(&mut g, BLOOD.name, None);
    let healer = arrives(&mut g, me, HEALER.name);
    let hit = arrives(&mut g, them, BIG.name);
    activates(&mut g, healer, hit);
    answers(&mut g, hit, 5, Opt::Yes);
    assert_eq!(damage(&g, [hit]), [0]);
    assert_eq!(g.s.player(me).life(), 20, "5 dealt and 5 gained");
}

/// Damage to a player asks nothing, and damage dealt where nothing can stop to ask goes to its own
/// recipient.
#[test]
fn it_is_about_creatures_and_defaults_to_no() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    casts(&mut g, BLOOD.name, None);
    let [healer, hit] = [HEALER.name, SMALL.name].map(|name| arrives(&mut g, me, name));
    g.pick(own(healer));
    g.pick(Opt::Player(them));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.player(them).life(), 15);
    let to = at(&g, hit);
    deal(&mut g, healer, to, 1);
    assert_eq!(damage(&g, [hit]), [1]);
}

/// Both effects apply to the same damage, so the controller of the creature chooses which player is
/// asked first (see CR 616.1). The other is asked if the first declines.
#[test]
fn the_creatures_controller_orders_the_offers_of_two_players() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    casts(&mut g, BLOOD.name, None);
    g.main(them);
    casts(&mut g, BLOOD.name, None);
    g.main(me);
    let healer = arrives(&mut g, me, HEALER.name);
    let hit = arrives(&mut g, them, BIG.name);
    activates(&mut g, healer, hit);
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, them));
    let theirs = (0..d.len())
        .filter_map(|at| d.candidates.option(crate::facade::Choice(at as u16)))
        .find(|opt| matches!(opt, Opt::Object(slot) if g.s.object(*slot).owner() == Some(them)))
        .expect("their card");
    g.pick(theirs);
    assert_eq!(g.current().player, them);
    answers(&mut g, hit, 5, Opt::No);
    assert_eq!(g.current().player, me);
    answers(&mut g, hit, 5, Opt::Yes);
    assert_eq!(damage(&g, [hit]), [0]);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 20));
}
