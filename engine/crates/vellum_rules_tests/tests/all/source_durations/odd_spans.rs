//! Spans that few cards have: "until the end of your next upkeep", "for as long as this creature
//! remains tapped and that creature's power remains less than or equal to this creature's power", "its
//! controller's next two untap steps", "started the turn untapped", "until that player's next turn"
//! of one card in a hand, a change to one land's mana that lasts for good, "for one spell this turn",
//! and a step that a player may skip each time.

use vellum_card::effect::build::{add_counters, change_mana, destroy, gain_life, this, you};
use vellum_card::{
    Amount, CastingOption, Comparison, Condition, CostPart, CounterKind, KeywordEffect, ManaChange,
    ManaColor, ManaCost, NextTime, Replacement, Stat, StatValue, Trigger, mana,
};

use super::*;
use crate::cast::cast;
use crate::facade::decision::Decision;
use crate::facade::{Replay, apply};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{T}: This creature's base power and toughness become 5/5 until the end of your next upkeep."
static SHAPER: CardDef = permanent!(
    "Test Shaper",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP).effect(
        &const {
            modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(5),
                    &Amount::Fixed(5),
                )],
                Duration::UntilEndOfYourNextUpkeep,
            )
        }
    )],
);

const WEAKER: Filter = Filter::stat(Stat::Power, Comparison::AtMost, StatValue::SourcePower);

/// Old Man of the Sea's ability.
static OLD_MAN: CardDef = permanent!(
    "Test Old Man",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP).targeting(CREATURE).effect(
        &const {
            modify(
                target(),
                &[Modification::Control],
                Duration::WhileSourceTappedAnd(&WEAKER),
            )
        }
    )],
);

/// A free instant: "You gain 1 life."
static HELD: CardDef = vellum_card::card(
    "Test Held",
    &[FREE.types(Types::INSTANT).abilities(ONE_LIFE)],
);

/// A free instant: "Target creature gets +1/+0 until end of turn."
static PUMP: CardDef = vellum_card::card(
    "Test Pump",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().targeting(CREATURE).effect(
            &const {
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                )
            },
        )])],
);

static FROZEN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipUntaps {
    objects: target(),
    steps: 2,
});
static FREEZES: [Effect; 2] = [Effect::Tap(target()), Effect::Keyword(&FROZEN)];

/// A free instant: "Tap target creature. It doesn't untap during its controller's next two untap
/// steps."
static FREEZE: CardDef = vellum_card::card(
    "Test Long Freeze",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(CREATURE)
        .effect(&const { sequence(&FREEZES) })])],
);

/// Rasputin Dreamweaver's upkeep trigger and limit.
static DREAMER: CardDef = permanent!(
    "Test Dreamer",
    Types::CREATURE,
    &[
        Ability::triggered(&const { Trigger::step(TurnStep::Upkeep, Players::You) })
            .only_if(&Condition::StartedTurnUntapped(Objects::This))
            .effect(&const { add_counters(this(), CounterKind::Dream, 1) }),
        Ability::rule_change(&const { RuleChange::counters_at_most(CounterKind::Dream, 7) }),
    ],
);

/// A free Phoenix: "If this creature would die, return it to its owner's hand instead. Until that
/// player's next turn, that player plays with that card revealed in their hand and can't play it."
static PHOENIX: CardDef = permanent!(
    "Test Phoenix",
    Types::CREATURE,
    &[Ability::replacing(
        &Replacement::THIS_DIES_TO_HAND_UNPLAYABLE
    )],
);

/// A free instant: "Destroy target creature."
static DOOM: CardDef = vellum_card::card(
    "Test Doom",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(CREATURE)
        .effect(&const { destroy(target()) })])],
);

static FADED: ManaChange = ManaChange::ColorlessOf {
    permanents: target(),
    color: ManaColor::White,
};

/// Quarum Trench Gnomes' ability, of any land.
static GNOME: CardDef = permanent!(
    "Test Gnome",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP)
        .target(&const { TargetSpec::permanent(Filter::Types(Types::LAND)) })
        .effect(&const { change_mana(&FADED, Duration::Indefinite) })],
);

/// North Star's ability, without its {4}.
static STAR: CardDef = permanent!(
    "Test Star",
    Types::ARTIFACT,
    &[Ability::activated(Cost::TAP).effect(&Effect::ChangeRule {
        rule: &RuleChange::SPEND_ANY_TYPE_FOR_ONE_SPELL,
        duration: Duration::EndOfTurn,
    })],
);

const fn sorcery(cost: ManaCost) -> Face {
    FREE.types(Types::SORCERY).cost(cost)
}
const ONE_LIFE: &[Ability] = &[Ability::spell().effect(&gain_life(you(), 1))];

static GREEN: CardDef =
    vellum_card::card("Test Green", &[sorcery(mana("{G}")).abilities(ONE_LIFE)]);
static COLORLESS: CardDef = vellum_card::card(
    "Test Colorless",
    &[sorcery(mana("{C}")).abilities(ONE_LIFE)],
);
static WHITE: CardDef =
    vellum_card::card("Test White", &[sorcery(mana("{W}")).abilities(ONE_LIFE)]);
/// {G} or {W}, each of which white mana pays only in part.
static HYBRID: CardDef = vellum_card::card(
    "Test Hybrid",
    &[sorcery(mana("{G/U}{W}")).abilities(ONE_LIFE)],
);
/// "Kicker {U}".
static KICKED: CardDef = vellum_card::card(
    "Test Kicked",
    &[Face {
        casting: &[CastingOption::Kicker {
            cost: mana("{U}"),
            min_x: 0,
            parts: &[],
        }],
        ..sorcery(mana("{G}")).abilities(ONE_LIFE)
    }],
);

/// "If you would begin your draw step, you may skip that step instead. If you do, you gain 2 life."
static FASTING: CardDef = permanent!(
    "Test Fasting",
    Types::ARTIFACT,
    &[Ability::replacing(
        &const { Replacement::may_skip_draw_step(2) }
    )],
);
/// "At the beginning of your draw step, you gain 1 life."
static DRAW_WATCH: CardDef = permanent!(
    "Test Draw Watch",
    Types::ARTIFACT,
    &[
        Ability::triggered(&const { Trigger::step(TurnStep::Draw, Players::You) })
            .effect(&const { gain_life(you(), 1) })
    ],
);

/// "Players skip their upkeep steps."
static NO_UPKEEP: CardDef = permanent!(
    "Test No Upkeep",
    Types::ARTIFACT,
    &[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::TakeStep(TurnStep::Upkeep),
        when: When::Never,
    })],
);
/// "At the beginning of your cleanup step, you gain 1 life. This ability triggers only once each turn."
static CLEANUP_WATCH: CardDef = permanent!(
    "Test Cleanup Watch",
    Types::ARTIFACT,
    &[
        Ability::triggered(&const { Trigger::step(TurnStep::Cleanup, Players::You) })
            .triggers_once_each_turn()
            .effect(&const { gain_life(you(), 1) })
    ],
);
/// {G} Sorcery. "As an additional cost to cast this spell, sacrifice a creature."
static ALTAR: CardDef = vellum_card::card(
    "Test Altar",
    &[Face {
        additional_cost: &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ..sorcery(mana("{G}")).abilities(ONE_LIFE)
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &HELD,
    &NO_UPKEEP,
    &CLEANUP_WATCH,
    &ALTAR,
    &LAND,
    &PLAIN,
    &SHAPER,
    &OLD_MAN,
    &PUMP,
    &FREEZE,
    &DREAMER,
    &PHOENIX,
    &DOOM,
    &GNOME,
    &STAR,
    &GREEN,
    &COLORLESS,
    &WHITE,
    &HYBRID,
    &KICKED,
    &FASTING,
    &DRAW_WATCH,
    &SWITCH,
    &TRINKET,
]);

const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (3, HELD.name),
    (3, NO_UPKEEP.name),
    (3, CLEANUP_WATCH.name),
    (3, ALTAR.name),
    (3, PLAIN.name),
    (3, SHAPER.name),
    (3, OLD_MAN.name),
    (4, PUMP.name),
    (3, FREEZE.name),
    (3, DREAMER.name),
    (3, PHOENIX.name),
    (3, DOOM.name),
    (3, GNOME.name),
    (3, STAR.name),
    (3, GREEN.name),
    (3, COLORLESS.name),
    (3, WHITE.name),
    (3, HYBRID.name),
    (3, KICKED.name),
    (3, FASTING.name),
    (3, DRAW_WATCH.name),
    (3, SWITCH.name),
    (3, TRINKET.name),
];

/// A game in which each player holds an instant they may always cast, so that no priority passes
/// unseen.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, HELD.name, Zone::Hand);
    }
    g
}

/// Casts the free instant `spell` of `player`'s at `at` and resolves it.
fn cast_at(g: &mut Game, player: Seat, spell: &str, at: Slot) {
    let spell = g.give(player, spell, Zone::Hand);
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(object_index(&d, at).unwrap_or(Choice(0)));
    }
    g.pass_both();
    check(g);
}

/// Passes until it is `active`'s turn at `step` and a player has priority with an empty stack, or is
/// asked something else, and answers each question on the way with `answer`.
fn advance_to(g: &mut Game, active: Seat, step: TurnStep, answer: &dyn Fn(&Decision) -> Choice) {
    loop {
        let d = g.decide();
        let there = g.s.turn().active() == active && g.s.turn().step() == step;
        if d.kind == DecisionKind::Priority {
            if there && g.s.stack().is_empty() {
                return;
            }
            // Not `Game::choose`, which would put a cleanup step's ability on the stack before the
            // engine asks whether one is waiting (see CR 514.3a).
            let pass = index_of(&d, Opt::Pass).unwrap();
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, pass);
        } else {
            g.choose(answer(&d));
        }
    }
}

fn first(_: &Decision) -> Choice {
    Choice(0)
}

fn power(g: &mut Game, slot: Slot) -> i64 {
    use vellum_kernel::Number as _;
    g.current();
    g.s.derived(slot).power.to_i64()
}

/// An effect "until the end of your next upkeep" still applies in that upkeep and has ended after it.
#[test]
fn it_lasts_through_the_next_upkeep_and_no_longer() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shaper = g.give(me, SHAPER.name, Zone::Battlefield);
    activate(&mut g, me, shaper, None);
    assert_eq!(power(&mut g, shaper), 5);
    advance_to(&mut g, them, TurnStep::Upkeep, &first);
    assert_eq!(
        power(&mut g, shaper),
        5,
        "another player's upkeep ends nothing"
    );
    advance_to(&mut g, me, TurnStep::Upkeep, &first);
    assert_eq!(power(&mut g, shaper), 5);
    advance_to(&mut g, me, TurnStep::Draw, &first);
    assert_eq!(power(&mut g, shaper), 1);
}

/// One that begins in the upkeep in which another ends lasts through the upkeep after it.
#[test]
fn one_begun_in_that_upkeep_outlasts_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first_one = g.give(me, SHAPER.name, Zone::Battlefield);
    activate(&mut g, me, first_one, None);
    advance_to(&mut g, me, TurnStep::Upkeep, &first);
    let d = g.current();
    let again = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { .. })))
        .expect("the untapped Shaper");
    g.choose(again);
    g.pass_both();
    advance_to(&mut g, me, TurnStep::Draw, &first);
    assert_eq!(power(&mut g, first_one), 5);
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    advance_to(&mut g, me, TurnStep::Upkeep, &first);
    assert_eq!(power(&mut g, first_one), 5);
    advance_to(&mut g, me, TurnStep::Draw, &first);
    assert_eq!(power(&mut g, first_one), 1);
}

/// Control ends for good once the creature is the stronger, and who controls the source doesn't
/// matter.
#[test]
fn control_ends_for_good_once_the_creature_is_stronger() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let old_man = g.give(me, OLD_MAN.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, old_man, Some(creature));
    assert_eq!(g.s.controller(creature), me, "its power is equal");
    cast_at(&mut g, me, PUMP.name, old_man);
    cast_at(&mut g, me, PUMP.name, creature);
    assert_eq!(g.s.controller(creature), me);
    g.s.board().set_controller(old_man, them);
    check(&mut g);
    assert_eq!(g.s.controller(creature), me, "no one else's source ends it");
    cast_at(&mut g, me, PUMP.name, creature);
    assert_eq!(g.s.controller(creature), them);
    cast_at(&mut g, me, PUMP.name, old_man);
    assert_eq!(g.s.controller(creature), them, "it never begins again");
}

/// The control ends as the source untaps, and never begins if the creature is the stronger as the
/// ability resolves. One that was stronger only while the ability waited is taken.
#[test]
fn the_power_is_compared_as_the_ability_resolves() {
    for (pumped, taken) in [(None, true), (Some(false), false), (Some(true), true)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let old_man = g.give(me, OLD_MAN.name, Zone::Battlefield);
        let creature = g.give(them, PLAIN.name, Zone::Battlefield);
        activate_with(&mut g, me, old_man, Some(creature), |g| {
            if let Some(both) = pumped {
                cast_at(g, me, PUMP.name, creature);
                if both {
                    cast_at(g, me, PUMP.name, old_man);
                }
            }
        });
        check(&mut g);
        assert_eq!(g.s.controller(creature) == me, taken, "{pumped:?}");
        g.s.board().set_tapped(old_man, false);
        check(&mut g);
        assert_eq!(g.s.controller(creature), them);
    }
}

/// "If [it] stops being tapped before its ability resolves, even if it becomes tapped again right
/// away", nothing begins, for every duration that asks for a tapped source.
#[test]
fn a_source_untapped_and_tapped_again_in_response_starts_nothing() {
    use crate::facade::replacement::event;
    for blinks in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let old_man = g.give(me, OLD_MAN.name, Zone::Battlefield);
        let creature = g.give(them, PLAIN.name, Zone::Battlefield);
        let switch = g.give(me, SWITCH.name, Zone::Battlefield);
        let trinket = g.give(them, TRINKET.name, Zone::Battlefield);
        let blink = |g: &mut Game, slot: Slot| {
            if blinks {
                g.s.note_source_untapped(slot);
                let permanent = g.s.permanent_at(slot).unwrap();
                let _: event::Event = g.s.set_tapped(permanent, false);
                let _: event::Event = g.s.set_tapped(permanent, true);
            }
        };
        activate_with(&mut g, me, old_man, Some(creature), |g| blink(g, old_man));
        check(&mut g);
        assert_eq!(g.s.controller(creature) == me, !blinks);
        activate_with(&mut g, me, switch, None, |g| blink(g, switch));
        advance_to(&mut g, them, TurnStep::Upkeep, &first);
        assert_eq!(tapped(&g, trinket), !blinks);
    }
}

/// Each of its controller's next two untap steps counts, and two such effects use up the same two.
#[test]
fn a_creature_stays_tapped_through_two_untap_steps() {
    for casts in [1, 2] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let creature = g.give(them, PLAIN.name, Zone::Battlefield);
        for _ in 0..casts {
            cast_at(&mut g, me, FREEZE.name, creature);
        }
        for stays in [true, true, false] {
            advance_to(&mut g, them, TurnStep::Upkeep, &first);
            assert_eq!(tapped(&g, creature), stays, "{casts} casts");
            advance_to(&mut g, me, TurnStep::Upkeep, &first);
        }
    }
}

/// An untap step in which it was untapped already is one of the two, and so is one of another
/// controller's.
#[test]
fn the_two_untap_steps_are_those_of_whoever_controls_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    cast_at(&mut g, me, FREEZE.name, creature);
    g.s.board().set_tapped(creature, false);
    advance_to(&mut g, them, TurnStep::Upkeep, &first);
    g.s.board().set_tapped(creature, true);
    g.s.board().set_controller(creature, me);
    advance_to(&mut g, me, TurnStep::Upkeep, &first);
    assert!(tapped(&g, creature), "the second of the two");
    advance_to(&mut g, them, TurnStep::Upkeep, &first);
    advance_to(&mut g, me, TurnStep::Upkeep, &first);
    assert!(!tapped(&g, creature));
}

/// "If [it] started the turn untapped" is read before the untap step, of a permanent that was there.
#[test]
fn what_untaps_in_the_untap_step_did_not_start_the_turn_untapped() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [untapped, was_tapped] = [(); 2].map(|()| g.give(me, DREAMER.name, Zone::Battlefield));
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    g.s.board().set_tapped(was_tapped, true);
    advance_to(&mut g, me, TurnStep::Draw, &first);
    let dreams = |g: &Game, slot| g.s.counters_of(slot, CounterKind::Dream);
    assert_eq!((dreams(&g, untapped), dreams(&g, was_tapped)), (1, 0));
    assert!(!tapped(&g, was_tapped));
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    advance_to(&mut g, me, TurnStep::Draw, &first);
    assert_eq!((dreams(&g, untapped), dreams(&g, was_tapped)), (2, 1));
}

/// Counters put on it stop at the limit, and a state-based action removes any beyond it (see CR
/// 704.5r).
#[test]
fn a_permanent_keeps_no_more_counters_than_its_limit() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let dreamer = g.give(me, DREAMER.name, Zone::Battlefield);
    let dreams = |g: &Game| g.s.counters_of(dreamer, CounterKind::Dream);
    (g.s.board().set_counters(dreamer, CounterKind::Dream, 10)).unwrap();
    check(&mut g);
    assert_eq!(dreams(&g), 7);
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    advance_to(&mut g, me, TurnStep::Draw, &first);
    assert_eq!(dreams(&g), 7);
}

/// The Phoenix that returned can't be played until its owner's next turn begins, and another can.
#[test]
fn only_the_phoenix_that_returned_waits_for_its_owners_next_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let phoenix = g.give(me, PHOENIX.name, Zone::Battlefield);
    let other = g.give(me, PHOENIX.name, Zone::Hand);
    cast_at(&mut g, me, DOOM.name, phoenix);
    assert_eq!(g.s.object(phoenix).zone(), Zone::Hand);
    assert!(g.s.knows(them, phoenix), "every player sees it");
    assert!(!g.offers_cast(phoenix));
    assert!(g.offers_cast(other));
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    assert!(g.s.is_barred_from_play(phoenix));
    advance_to(&mut g, me, TurnStep::PrecombatMain, &first);
    assert!(g.offers_cast(phoenix));
}

/// White mana of that very land becomes colorless whoever taps it, after the Gnome has left too.
#[test]
fn a_lands_white_mana_stays_colorless_for_good() {
    let mut g = game();
    let me = g.me;
    let land = g.give(me, LAND.name, Zone::Battlefield);
    let gnome = g.give(me, GNOME.name, Zone::Battlefield);
    let white = g.give(me, WHITE.name, Zone::Hand);
    let colorless = g.give(me, COLORLESS.name, Zone::Hand);
    assert!(g.offers_cast(white) && !g.offers_cast(colorless));
    activate(&mut g, me, gnome, Some(land));
    remove(&mut g, gnome);
    assert!(!g.offers_cast(white) && g.offers_cast(colorless));
    let other = g.give(me, LAND.name, Zone::Battlefield);
    assert!(g.offers_cast(white), "another land is not changed");
    remove(&mut g, other);
    g.pick(cast(colorless));
    g.pass_both();
    assert!(tapped(&g, land));
    advance_to(&mut g, me, TurnStep::PrecombatMain, &first);
    assert!(!g.offers_cast(white), "it lasts for good");
}

/// Uses the Star and gives the player `lands` lands.
fn starred(lands: usize) -> (Game, Seat) {
    let mut g = game();
    let me = g.me;
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let star = g.give(me, STAR.name, Zone::Battlefield);
    activate(&mut g, me, star, None);
    (g, me)
}

/// White mana pays for one spell of another color. No question is asked where nothing else could.
#[test]
fn mana_of_any_type_pays_for_one_spell() {
    let (mut g, me) = starred(2);
    let green = g.give(me, GREEN.name, Zone::Hand);
    let colorless = g.give(me, COLORLESS.name, Zone::Hand);
    assert!(g.offers_cast(green) && g.offers_cast(colorless));
    g.pick(cast(colorless));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.pass_both();
    assert_eq!(g.s.object(colorless).zone(), Zone::Graveyard);
    assert!(!g.offers_cast(green), "the effect is used up");
}

/// The player is asked for a spell that they can pay for without the effect only where the effect
/// changes which mana pays, and a no keeps it for another spell. It ends with the turn.
#[test]
fn a_spell_paid_without_it_leaves_it() {
    let (mut g, me) = starred(3);
    let [white, second] = [(); 2].map(|()| g.give(me, WHITE.name, Zone::Hand));
    let green = g.give(me, GREEN.name, Zone::Hand);
    for (spell, answer) in [(white, Opt::No), (second, Opt::Yes)] {
        g.pick(cast(spell));
        let d = g.current();
        assert_eq!(d.prompt.purpose, vellum_card::Purpose::SpendAnyType);
        g.pick(answer);
        g.pass_both();
        assert_eq!(g.offers_cast(green), answer == Opt::No);
    }
    let (mut g, me) = starred(1);
    let green = g.give(me, GREEN.name, Zone::Hand);
    advance_to(&mut g, me, TurnStep::PrecombatMain, &|_| Choice(0));
    advance_to(&mut g, me, TurnStep::End, &first);
    let them = g.them;
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    advance_to(&mut g, me, TurnStep::PrecombatMain, &first);
    assert!(!g.offers_cast(green), "it ended with the turn");
}

/// It pays the mana cost, hybrid symbols and all, and no additional cost.
#[test]
fn it_pays_no_additional_cost() {
    let (mut g, me) = starred(4);
    let hybrid = g.give(me, HYBRID.name, Zone::Hand);
    let kicked = g.give(me, KICKED.name, Zone::Hand);
    assert!(g.offers_cast(hybrid));
    let d = g.current();
    let ways = (0..d.len())
        .filter(|&i| {
            matches!(d.candidates.option(Choice(i as u16)),
                Some(Opt::Cast { slot, .. }) if slot == kicked)
        })
        .count();
    assert_eq!(ways, 1, "white mana doesn't pay the {{U}} of the kicker");
    g.pick(cast(kicked));
    g.pass_both();
    assert_eq!(g.s.object(kicked).zone(), Zone::Graveyard);
}

/// A skipped draw step draws nothing and triggers nothing, and the life comes as the main phase
/// begins. The player is asked each time.
#[test]
fn a_skipped_draw_step_gains_life_and_triggers_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, FASTING.name, Zone::Battlefield);
    g.give(me, DRAW_WATCH.name, Zone::Battlefield);
    let asks = |want: Opt| {
        move |d: &Decision| {
            if d.prompt.purpose == vellum_card::Purpose::SkipStep {
                index_of(d, want).unwrap()
            } else {
                Choice(0)
            }
        }
    };
    let state = |g: &Game| (g.s.hand_size(me), g.s.player(me).life());
    for (answer, drawn, gained) in [(Opt::Yes, 0, 2), (Opt::No, 1, 1), (Opt::Yes, 0, 2)] {
        advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
        let (hand, life) = state(&g);
        advance_to(&mut g, me, TurnStep::PrecombatMain, &asks(answer));
        assert_eq!(state(&g), (hand + drawn, life + gained), "{answer:?}");
    }
}

/// Two of them ask in turn, and one step is skipped once.
#[test]
fn a_step_is_skipped_once() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, FASTING.name, Zone::Battlefield);
    g.give(me, FASTING.name, Zone::Battlefield);
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    let life = g.s.player(me).life();
    let asked = std::cell::Cell::new(0);
    advance_to(&mut g, me, TurnStep::PrecombatMain, &|d| {
        if d.prompt.purpose != vellum_card::Purpose::SkipStep {
            return Choice(0);
        }
        asked.set(asked.get() + 1);
        index_of(d, if asked.get() == 1 { Opt::No } else { Opt::Yes }).unwrap()
    });
    assert_eq!((asked.get(), g.s.player(me).life()), (2, life + 2));
}

/// Where the upkeep is skipped, the turn begins with the question about its draw step.
#[test]
fn the_draw_step_after_a_skipped_upkeep_may_be_skipped() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, FASTING.name, Zone::Battlefield);
    g.give(me, NO_UPKEEP.name, Zone::Battlefield);
    advance_to(&mut g, them, TurnStep::PrecombatMain, &first);
    let life = g.s.player(me).life();
    advance_to(&mut g, me, TurnStep::PrecombatMain, &|d| {
        index_of(d, Opt::Yes).unwrap_or(Choice(0))
    });
    assert_eq!(g.s.player(me).life(), life + 2);
}

/// A cleanup step in which players got priority is followed by another one, in a game where a step may
/// be skipped too (see CR 514.3a).
#[test]
fn a_second_cleanup_step_still_ends_what_lasts_until_end_of_turn() {
    let mut g = game();
    let me = g.me;
    g.give(me, FASTING.name, Zone::Battlefield);
    g.give(me, CLEANUP_WATCH.name, Zone::Battlefield);
    let creature = g.give(me, PLAIN.name, Zone::Battlefield);
    let pump = g.give(me, PUMP.name, Zone::Hand);
    advance_to(&mut g, me, TurnStep::Cleanup, &first);
    let turn = g.s.turn().number();
    g.pick(cast(pump));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(object_index(&d, creature).unwrap_or(Choice(0)));
    }
    g.pass_both();
    assert_eq!(power(&mut g, creature), 2);
    let them = g.them;
    advance_to(&mut g, them, TurnStep::Upkeep, &first);
    assert_eq!(g.s.turn().number(), turn + 1);
    assert_eq!(power(&mut g, creature), 1);
}

/// It pays the mana cost of a spell with another cost to pay beside it.
#[test]
fn it_pays_beside_an_additional_cost_that_is_no_mana() {
    let (mut g, me) = starred(1);
    let creature = g.give(me, PLAIN.name, Zone::Battlefield);
    let altar = g.give(me, ALTAR.name, Zone::Hand);
    assert!(g.offers_cast(altar));
    g.pick(cast(altar));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(altar).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
}
