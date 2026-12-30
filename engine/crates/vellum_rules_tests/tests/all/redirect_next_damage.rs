//! The next few damage that is dealt to something else ([`vellum_card::Rewrite::RedirectNext`], CR
//! 614.9): the damage of one event is split between its recipient and the new one, what is left of
//! the redirection waits for later damage, and it does nothing while the new recipient can't be
//! dealt damage.

use vellum_card::effect::build::{
    add_counters, creature as a_creature, deal_damage_to, deal_damage_to_any_target,
    prevent_damage, redirect_next_event_from_chosen_source_to_target, redirect_next_to_any_target,
    sequence,
};
use vellum_card::phrases::damage_times;
use vellum_card::prelude::{Governed, RuleChange, When, card};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CounterKind, DamageMatch, Duration, Effect, Face, Filter,
    Keywords, ManaCost, ObjectAbility, Objects, Players, PreventSide, Prevention, Recipients,
    Replaced, Replacement, Rewrite, SpecIx, TargetSpec, Trigger, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

const fn detour(name: &'static str) -> CardDef {
    const FACES: &[Face] = &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_to_any_target(2))])];
    card(name, FACES)
}
static DETOUR: CardDef = detour("Test Detour");
static BYPASS: CardDef = detour("Test Bypass");

/// "The next 3 damage that would be dealt to you and/or permanents you control this turn is dealt
/// to target creature instead."
static LIGHTNING_ROD: CardDef = card(
    "Test Rod",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Both(
                    Players::You,
                    Objects::All {
                        zone: CardZone::Battlefield,
                        filter: Filter::Whose(&Players::You),
                    },
                )),
                combat: None,
            },
            rewrite: Rewrite::RedirectNext {
                amount: vellum_card::RedirectedAmount::Fixed(3),
                to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
                choose_source: false,
            },
            duration: Duration::EndOfTurn,
        })])],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
);
static BIG: CardDef = card(
    "Test Big",
    &[FREE.types(Types::CREATURE).power_toughness(5, 9)],
);
static SMALL: CardDef = card(
    "Test Small",
    &[FREE.types(Types::CREATURE).power_toughness(1, 9)],
);
/// "Lifelink. {0}: This creature deals 5 damage to any target."
static HEALER: CardDef = card(
    "Test Healer",
    &[FREE
        .types(Types::CREATURE)
        .keywords(Keywords::LIFELINK)
        .power_toughness(5, 9)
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
            to: Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: CardZone::Battlefield,
                    filter: a_creature(),
                },
            ),
            amount: Amount::Fixed(2),
        })])],
);
/// "Whenever you gain life, put a +1/+1 counter on this creature."
static WITNESS: CardDef = card(
    "Test Witness",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 9)
        .abilities(&[Ability::triggered(&Trigger::gains_life(Players::You))
            .effect(&add_counters(Objects::This, CounterKind::PlusOne, 1))])],
);

/// "The next time a source of your choice would deal damage to target creature this turn, that
/// source deals that damage to you instead."
static MONOLITH: CardDef = card(
    "Test Monolith",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&redirect_next_event_from_chosen_source_to_target(
            Recipients::Players(Players::You),
        ))])],
);
/// "The next time a source of your choice would deal damage to you this turn, prevent all but 1
/// of that damage."
static FIELD: CardDef = card(
    "Test Field",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&prevent_damage(
            Recipients::Players(Players::You),
            Prevention::NextTimeAllBut(1),
            Some(&Filter::Any),
            PreventSide::To,
            false,
        ))])],
);
/// "This spell deals 2 damage to you. Prevent 5 of that damage."
static LEAK: CardDef = card(
    "Test Leak",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            prevent_damage(
                Recipients::Players(Players::You),
                Prevention::OfThisDamage(&Amount::Fixed(5)),
                None,
                PreventSide::To,
                false,
            ),
            deal_damage_to(Players::You, 2),
        ]))])],
);
/// "For each 1 damage that would be dealt to this creature, if it has a +1/+1 counter on it,
/// remove a +1/+1 counter from it and prevent that 1 damage."
static HYDRA: CardDef = card(
    "Test Hydra",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 9)
        .abilities(&[Ability::replacing(
            &Replacement::prevents_one_damage_per_counter_removed(CounterKind::PlusOne),
        )])],
);

/// "When this creature dies, its owner loses 3 life."
static MOURNER: CardDef = card(
    "Test Mourner",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::DIES).effect(&Effect::LoseLife {
                player: Players::OwnerOf(Objects::This),
                amount: Amount::Fixed(3),
            }),
        ])],
);

/// "{0}: The next time target creature would deal combat damage to this creature this turn, that
/// creature deals that damage to itself instead."
static DANCER: CardDef = card(
    "Test Dancer",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 9)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&Effect::ReplaceDamage {
                matching: &DamageMatch {
                    source: Filter::OneOf(&Objects::Target(SpecIx::new(0))),
                    to: Some(Recipients::Permanents(Objects::This)),
                    combat: Some(true),
                },
                rewrite: Rewrite::RedirectNextEvent {
                    to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
                    choose_source: false,
                },
                duration: Duration::EndOfTurn,
            })])],
);
/// "All combat damage that would be dealt to you this turn by target creature is dealt to its
/// controller instead."
static MIRROR: CardDef = card(
    "Test Mirror",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DamageMatch {
                source: Filter::OneOf(&Objects::Target(SpecIx::new(0))),
                to: Some(Recipients::Players(Players::You)),
                combat: Some(true),
            },
            rewrite: Rewrite::RedirectAllToController,
            duration: Duration::EndOfTurn,
        })])],
);
/// "All damage that would be dealt to target creature this turn is dealt to you instead."
static VALOR: CardDef = card(
    "Test Valor",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(Objects::Target(SpecIx::new(0)))),
                combat: None,
            },
            rewrite: Rewrite::DealtToPlayer(Players::You),
            duration: Duration::EndOfTurn,
        })])],
);
/// "If damage would be dealt to a player, that player exiles that many cards from the top of their
/// library instead."
static SANCTUARY: CardDef = card(
    "Test Sanctuary",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::EachPlayer)),
                combat: None,
            }),
            rewrite: Rewrite::InsteadDamagedPlayerExiles,
            ..Replacement::NONE
        })])],
);
/// "Damage can't be prevented."
static NO_PREVENTION: CardDef = card(
    "Test No Prevention",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DETOUR,
    &BYPASS,
    &LIGHTNING_ROD,
    &DOUBLER,
    &BIG,
    &SMALL,
    &HEALER,
    &QUAKE,
    &WITNESS,
    &MONOLITH,
    &FIELD,
    &LEAK,
    &HYDRA,
    &MOURNER,
    &DANCER,
    &MIRROR,
    &VALOR,
    &SANCTUARY,
    &NO_PREVENTION,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, DETOUR.name),
    (1, BYPASS.name),
    (1, LIGHTNING_ROD.name),
    (1, DOUBLER.name),
    (3, BIG.name),
    (2, SMALL.name),
    (1, HEALER.name),
    (1, QUAKE.name),
    (1, WITNESS.name),
    (1, MONOLITH.name),
    (1, FIELD.name),
    (1, LEAK.name),
    (1, HYDRA.name),
    (1, MOURNER.name),
    (1, DANCER.name),
    (1, MIRROR.name),
    (1, VALOR.name),
    (1, SANCTUARY.name),
    (1, NO_PREVENTION.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the spell `name` at `target`, choosing `source` as it resolves.
fn casts(g: &mut Game, name: &str, target: Opt, source: Slot) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(target);
    g.pass_both();
    g.pick_object(source);
}

/// Deals `amount` noncombat damage from `source` to `to`.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
}

fn to(g: &Game, slot: Slot) -> Recipient {
    Recipient::Permanent(g.s.object_ref(slot))
}

#[test]
fn damage_beyond_the_amount_is_dealt_to_its_own_recipient() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    casts(&mut g, DETOUR.name, Opt::Object(target), source);
    assert!(g.s.has_damage_effects());
    deal(&mut g, source, Recipient::Player(me), 5);
    assert_eq!(g.s.player(me).life(), 17);
    assert_eq!(g.s.object(target).damage(), 2);
    assert!(!g.s.has_damage_effects(), "it is used up");
    deal(&mut g, source, Recipient::Player(me), 2);
    assert_eq!(g.s.player(me).life(), 15);
    assert_eq!(g.s.object(target).damage(), 2);
}

#[test]
fn you_and_your_permanents_share_the_amount_and_other_damage_leaves_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let other = g.give(them, BIG.name, Zone::Battlefield);
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    casts(&mut g, DETOUR.name, Opt::Object(target), source);
    // It arrived after the spell resolved.
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    deal(&mut g, other, Recipient::Player(me), 1);
    deal(&mut g, source, Recipient::Player(them), 1);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (19, 19));
    assert_eq!(g.s.object(target).damage(), 0);
    let to_mine = to(&g, mine);
    deal(&mut g, source, to_mine, 1);
    assert_eq!(g.s.object(mine).damage(), 0);
    assert_eq!(g.s.object(target).damage(), 1);
    deal(&mut g, source, Recipient::Player(me), 3);
    assert_eq!(g.s.player(me).life(), 17);
    assert_eq!(g.s.object(target).damage(), 2);
}

/// Nothing of it is used up by damage that it does nothing about, and damage to the new recipient
/// itself uses it up.
#[test]
fn a_recipient_that_left_is_dealt_nothing_and_your_own_creature_may_be_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    casts(&mut g, DETOUR.name, Opt::Object(target), source);
    g.s.move_object(&mut Sink::off(), target, Zone::Graveyard, Place::Top)
        .unwrap();
    deal(&mut g, source, Recipient::Player(me), 2);
    assert_eq!(g.s.player(me).life(), 18);

    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    casts(&mut g, BYPASS.name, Opt::Object(mine), source);
    let to_mine = to(&g, mine);
    deal(&mut g, source, to_mine, 1);
    assert_eq!(g.s.object(mine).damage(), 1);
    deal(&mut g, source, Recipient::Player(me), 2);
    assert_eq!(g.s.object(mine).damage(), 2);
    assert_eq!(g.s.player(me).life(), 17);
}

#[test]
fn with_no_source_chosen_any_source_counts() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let sources = [(); 2].map(|()| g.give(them, BIG.name, Zone::Battlefield));
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    let spell = g.give(me, LIGHTNING_ROD.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(target);
    g.pass_both();
    for source in sources {
        deal(&mut g, source, Recipient::Player(me), 2);
    }
    assert_eq!(g.s.object(target).damage(), 3);
    assert_eq!(g.s.player(me).life(), 19);
}

/// Two spells with different targets are told apart by their cards, and each takes its 2 damage.
#[test]
fn the_affected_player_orders_two_redirections_of_one_spells_damage() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let targets = [(); 2].map(|()| g.give(them, SMALL.name, Zone::Battlefield));
    casts(&mut g, DETOUR.name, Opt::Object(targets[0]), source);
    casts(&mut g, BYPASS.name, Opt::Object(targets[1]), source);
    deal(&mut g, source, Recipient::Player(me), 5);
    assert_eq!(g.s.player(me).life(), 19);
    for target in targets {
        assert_eq!(g.s.object(target).damage(), 2);
    }
}

/// All the damage of an instruction is replaced before any of it is dealt. P0 is dealt the damage
/// first, so theirs is redirected and their creature's is not.
#[test]
fn one_instruction_redirects_only_the_amount_in_all() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    let target = g.give(them, BIG.name, Zone::Battlefield);
    let quake = g.give(me, QUAKE.name, Zone::Hand);
    g.pick(cast(quake));
    casts(&mut g, DETOUR.name, Opt::Object(target), quake);
    g.pass_both();
    let dealt =
        u32::from(g.s.object(mine).damage()) + u32::try_from(20 - g.s.player(me).life()).unwrap();
    assert_eq!(dealt, 2, "2 of the 4 damage to you and yours");
    assert_eq!(g.s.object(target).damage(), 4);
    assert_eq!(g.s.player(them).life(), 18);
}

/// The same source deals both parts at the same time, so its lifelink is one life gain (see CR
/// 702.15e).
#[test]
fn both_parts_are_one_life_gain_of_the_source() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let witness = g.give(me, WITNESS.name, Zone::Battlefield);
    let source = g.give(me, HEALER.name, Zone::Battlefield);
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    casts(&mut g, DETOUR.name, Opt::Object(target), source);
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    g.pick(Opt::Player(me));
    g.pass_both();
    assert_eq!(g.s.object(target).damage(), 2);
    assert_eq!(
        g.s.player(me).life(),
        22,
        "3 damage dealt and 5 life gained"
    );
    g.pass_both();
    assert_eq!(g.s.power(&g.t, witness), 2, "it triggered once");
}

/// See CR 616.1. Doubled first, 2 damage is 4, and 2 of it is redirected. Redirected first, all of
/// it is, and is doubled then.
#[test]
fn a_doubled_damage_is_ordered_with_the_redirection() {
    for (doubled_first, life, damage) in [(true, 18, 6), (false, 20, 8)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let doubler = g.give(them, DOUBLER.name, Zone::Battlefield);
        let target = g.give(them, BIG.name, Zone::Battlefield);
        let quake = g.give(me, QUAKE.name, Zone::Hand);
        g.pick(cast(quake));
        let spell = g.give(me, DETOUR.name, Zone::Hand);
        g.pick(cast(spell));
        g.pick(Opt::Object(target));
        g.pass_both();
        g.pick_object(quake);
        g.pass_both();
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::ChooseObject);
        g.pick(Opt::Object(if doubled_first { doubler } else { spell }));
        assert_eq!(g.s.player(me).life(), life);
        assert_eq!(g.s.object(target).damage(), damage);
        assert_eq!(g.s.player(them).life(), 16);
    }
}

/// The creature is the target, not the source chosen: all of the next damage from that source to
/// it is dealt to you, and nothing once it has left (see CR 614.9).
#[test]
fn all_the_next_damage_to_a_target_creature_is_dealt_to_you() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let other = g.give(them, BIG.name, Zone::Battlefield);
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    let spell = g.give(me, MONOLITH.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(target);
    g.pass_both();
    g.pick_object(source);
    let to_target = to(&g, target);
    deal(&mut g, other, to_target, 1);
    assert_eq!(g.s.object(target).damage(), 1);
    deal(&mut g, source, to_target, 3);
    assert_eq!(
        (g.s.object(target).damage(), g.s.player(me).life()),
        (1, 17)
    );
    deal(&mut g, source, to_target, 2);
    assert_eq!(g.s.object(target).damage(), 3);
}

#[test]
fn all_but_one_of_the_next_damage_is_prevented_and_the_shield_is_gone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let spell = g.give(me, FIELD.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick_object(source);
    deal(&mut g, source, Recipient::Player(me), 5);
    assert_eq!(g.s.player(me).life(), 19);
    deal(&mut g, source, Recipient::Player(me), 5);
    assert_eq!(g.s.player(me).life(), 14);
}

/// "Prevent X of that damage" leaves no shield for other damage when X is more than was dealt.
#[test]
fn preventing_part_of_this_damage_leaves_nothing_behind() {
    let mut g = game();
    let me = g.me;
    let spell = g.give(me, LEAK.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 20);
    assert!(!g.s.has_damage_effects());
}

/// Damage beyond the counters is dealt.
#[test]
fn one_damage_is_prevented_for_each_counter_removed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let hydra = g.give(me, HYDRA.name, Zone::Battlefield);
    g.s.board()
        .set_counters(hydra, CounterKind::PlusOne, 3)
        .unwrap();
    let to_hydra = to(&g, hydra);
    deal(&mut g, source, to_hydra, 2);
    assert_eq!(g.s.object(hydra).damage(), 0);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 1);
    deal(&mut g, source, to_hydra, 4);
    assert_eq!(g.s.object(hydra).damage(), 3);
    assert_eq!(g.s.counters_of(hydra, CounterKind::PlusOne), 0);
}

/// "Its owner" in a dies trigger is read of the permanent that left.
#[test]
fn the_owner_of_a_creature_that_died_is_found() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let mourner = g.give(me, MOURNER.name, Zone::Battlefield);
    let to_mourner = to(&g, mourner);
    deal(&mut g, source, to_mourner, 1);
    crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.object(mourner).zone(), Zone::Graveyard);
    // The trigger of its death goes on the stack and resolves.
    // The first answer of each decision: the trigger's order, then passing until it resolves.
    for _ in 0..4 {
        g.current();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.player(me).life(), 17);
}

/// Deals `amount` combat damage from `source` to `to`.
fn strike(g: &mut Game, source: Slot, to: Recipient, amount: u8) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, true).unwrap();
}

/// Activates `slot`'s ability targeting `target` and lets it resolve.
fn activates(g: &mut Game, slot: Slot, target: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(target);
    g.pass_both();
}

/// Casts the spell `name` at `target` and lets it resolve.
fn casts_at(g: &mut Game, name: &str, target: Slot) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(target);
    g.pass_both();
}

/// Two activations send the next two events back to the attacker, never one of them twice.
#[test]
fn each_redirection_to_the_source_takes_one_whole_event() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let dancer = g.give(me, DANCER.name, Zone::Battlefield);
    let attacker = g.give(them, BIG.name, Zone::Battlefield);
    activates(&mut g, dancer, attacker);
    activates(&mut g, dancer, attacker);
    let to_dancer = to(&g, dancer);
    deal(&mut g, attacker, to_dancer, 1);
    assert_eq!(g.s.object(dancer).damage(), 1, "only combat damage moves");
    for taken in [2, 4] {
        strike(&mut g, attacker, to_dancer, 2);
        assert_eq!(g.s.object(attacker).damage(), taken);
        assert_eq!(g.s.object(dancer).damage(), 1);
    }
    strike(&mut g, attacker, to_dancer, 2);
    assert_eq!(g.s.object(dancer).damage(), 3);
}

#[test]
fn all_combat_damage_of_one_creature_to_you_goes_to_its_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let attacker = g.give(them, BIG.name, Zone::Battlefield);
    let other = g.give(them, BIG.name, Zone::Battlefield);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    casts_at(&mut g, MIRROR.name, attacker);
    for _ in 0..2 {
        strike(&mut g, attacker, Recipient::Player(me), 3);
    }
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 14));
    strike(&mut g, other, Recipient::Player(me), 1);
    deal(&mut g, attacker, Recipient::Player(me), 2);
    let to_mine = to(&g, mine);
    strike(&mut g, attacker, to_mine, 1);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (17, 14));
    assert_eq!(g.s.object(mine).damage(), 1);
}

/// The creature may be anyone's, and damage of any kind from any source moves, more than once.
#[test]
fn all_damage_to_a_creature_is_dealt_to_you_instead() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    let target = g.give(them, SMALL.name, Zone::Battlefield);
    casts_at(&mut g, VALOR.name, target);
    let to_target = to(&g, target);
    deal(&mut g, source, to_target, 2);
    strike(&mut g, source, to_target, 3);
    assert_eq!(g.s.player(me).life(), 15);
    assert_eq!(g.s.object(target).damage(), 0);
    deal(&mut g, source, Recipient::Player(them), 1);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (15, 19));
}

/// It is no prevention, so damage that can't be prevented is replaced too. Each player exiles from
/// their own library, all of it where it holds fewer, and loses no life.
#[test]
fn damage_to_a_player_exiles_from_their_library_instead() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let source = g.give(them, BIG.name, Zone::Battlefield);
    g.give(me, SANCTUARY.name, Zone::Battlefield);
    g.give(me, NO_PREVENTION.name, Zone::Battlefield);
    let (mine, theirs) = (g.s.library(me).len(), g.s.library(them).len());
    deal(&mut g, source, Recipient::Player(me), 3);
    strike(&mut g, source, Recipient::Player(them), 2);
    assert_eq!(g.s.library(me).len(), mine - 3);
    assert_eq!(g.s.library(them).len(), theirs - 2);
    deal(&mut g, source, Recipient::Player(me), 200);
    deal(&mut g, source, Recipient::Player(me), 1);
    assert_eq!(g.s.library(me).len(), 0);
    assert_eq!((g.s.player(me).life(), g.s.player(them).life()), (20, 20));
}
