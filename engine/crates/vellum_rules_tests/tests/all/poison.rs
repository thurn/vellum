//! Poison counters: the ten-poison loss (see CR 704.5c) and toxic (see CR 702.164), with
//! test-only cards.
//!
//! Implements: none. Exercises the poison state-based action and toxic's combat damage.

use vellum_card::effect::build::{permanents, target, you};
use vellum_card::phrases::creature_you_control;
use vellum_card::{
    Ability, Amount, CardDef, CastingOption, Comparison, Condition, CopyChange, CopyException,
    Cost, CounterKind, DamageInstruction, Effect, ExceptIx, Face, FaceIx, Filter, GrantIx,
    Keywords, LayerSpec, Modification, ObjectAbility, Players, PreventSide, Prevention, Recipients,
    TargetSpec, Types, mana,
};

use super::{LAND, cast::Game};
use crate::facade::additions::Addition;
use crate::facade::combat::damage;
use crate::facade::decision::{DecisionKind, Outcome};
use crate::facade::ids::{Seat, Slot};
use crate::facade::next;
use crate::facade::replacement::event::{Event, LossCause, Recipient, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, Replay, Scratch, Step, TurnStep};

const POISON: CounterKind = CounterKind::Poison;

const fn creature(power: i8, keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(2),
        keywords,
        abilities,
        ..Face::EMPTY
    }
}

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
}

static TOXIC_ONE: CardDef = card(
    "Test Toxic One",
    &creature(2, Keywords::NONE, &[Ability::toxic(1)]),
);
static TOXIC_TWO: CardDef = card(
    "Test Toxic Two",
    &creature(2, Keywords::NONE, &[Ability::toxic(2)]),
);
static DOUBLE: CardDef = card(
    "Test Toxic Double Striker",
    &creature(2, Keywords::DOUBLE_STRIKE, &[Ability::toxic(1)]),
);
static BEAR: CardDef = card("Test Bear", &creature(2, Keywords::NONE, &[]));

/// "Creatures you control have toxic 1."
static GRANTER: CardDef = CardDef {
    name: "Test Toxic Granter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::Grant(GrantIx::new(0))],
        })],
        grants: &[Ability::toxic(1)],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Creatures with toxic get +1/+1."
static PUMPER: CardDef = card(
    "Test Toxic Pumper",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::WithToxic,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })],
        ..Face::EMPTY
    },
);

/// "As long as an opponent has three or more poison counters, creatures you control with toxic
/// have lifelink."
static HIVE: CardDef = card(
    "Test Toxic Hive",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature_you_control(), Filter::WithToxic])),
            condition: Some(Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::PlayerCounters(Players::You, POISON),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        })],
        ..Face::EMPTY
    },
);

/// "Creatures lose all abilities."
static ERASER: CardDef = card(
    "Test Toxic Eraser",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })],
        ..Face::EMPTY
    },
);

/// Lists the copy exception "except it has toxic 1", which a test applies itself.
static EXCEPTION: CardDef = card(
    "Test Toxic Exception",
    &Face {
        types: Types::ENCHANTMENT,
        grants: &[Ability::toxic(1)],
        excepts: &[CopyException(&[CopyChange::Has(GrantIx::new(0))])],
        ..Face::EMPTY
    },
);

/// A 2/2 creature with "Mutate {1}" and no toxic, so that the game has merged permanents.
static MUTATOR: CardDef = card(
    "Test Toxicless Mutator",
    &Face {
        casting: &[CastingOption::mutate(mana("{1}"), 0)],
        ..creature(
            2,
            Keywords::NONE,
            &[Ability::spell()
                .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
                .effect(&Effect::Mutate(target()))],
        )
    },
);

/// "{0}: Prevent the next 1 damage that would be dealt to you this turn."
static WARD: CardDef = CardDef {
    name: "Test Damage Ward",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&Effect::Damage(
            DamageInstruction::PreventDamage {
                to: Recipients::Players(you()),
                prevention: Prevention::Next(1),
                from: None,
                side: PreventSide::To,
                combat_only: false,
                then: None,
            },
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A planeswalker with loyalty 5.
static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &TOXIC_ONE, &TOXIC_TWO, &DOUBLE, &BEAR, &GRANTER, &WARD, &WALKER, &PUMPER, &ERASER,
    &HIVE, &EXCEPTION, &MUTATOR,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Toxic One"),
    (2, "Test Toxic Two"),
    (2, "Test Toxic Double Striker"),
    (2, "Test Bear"),
    (2, "Test Toxic Granter"),
    (2, "Test Damage Ward"),
    (2, "Test Walker"),
    (2, "Test Toxic Pumper"),
    (2, "Test Toxic Eraser"),
    (2, "Test Toxic Hive"),
    (2, "Test Toxic Exception"),
    (2, "Test Toxicless Mutator"),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    g
}

fn poison(g: &Game, player: Seat) -> u8 {
    g.s.player_counters_of(player, POISON)
}

/// Runs the game to its next decision or its end, returning the end's outcome.
fn run(g: &mut Game) -> Option<Outcome> {
    match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
        Step::Decide(_) => None,
        Step::Over(o) => Some(o),
    }
}

/// The cause the last loss event gave for `player`.
fn cause(g: &Game, player: Seat) -> Option<LossCause> {
    g.x.events.events().iter().rev().find_map(|e| match *e {
        Event::Lose { player: p, cause } if p == player => Some(cause),
        _ => None,
    })
}

/// Attacks with `attackers` (at the defending player, or at `walker`), has the defender block
/// as `blocks` says, and plays on to the end of combat.
fn attack(g: &mut Game, attackers: &[Slot], walker: Option<Slot>, blocks: &[Slot]) {
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::Attacker {
            break;
        }
        g.choose(Choice(0));
    }
    for &slot in attackers {
        g.pick(Opt::Attack { slot, band: None });
        if g.current().kind == DecisionKind::AttackTarget {
            g.pick(Opt::Defender(walker));
        }
    }
    if g.current().kind == DecisionKind::Attacker {
        g.pick(Opt::Done);
    }
    let mut blocks = blocks.iter();
    while g.s.turn().step() < TurnStep::EndOfCombat {
        let d = match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(_) => break,
        };
        match d.kind {
            DecisionKind::Blocker => match blocks.next() {
                Some(&blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            _ => g.choose(Choice(0)),
        }
    }
}

/// Sets `player`'s poison counters to `count`.
fn give_poison(g: &mut Game, player: Seat, count: u8) {
    g.s.add_player_counters(player, POISON, count).unwrap();
}

#[test]
fn ten_poison_counters_lose_the_game_and_nine_do_not() {
    let mut g = game();
    {
        let who = g.them;
        give_poison(&mut g, who, 9);
    }
    assert_eq!(run(&mut g), None);
    {
        let who = g.them;
        give_poison(&mut g, who, 1);
    }
    assert_eq!(run(&mut g), Some(Outcome::Win(g.me)));
    assert_eq!(cause(&g, g.them), Some(LossCause::Poison));
}

#[test]
fn both_players_reaching_ten_at_once_is_a_draw() {
    let mut g = game();
    {
        let who = g.me;
        give_poison(&mut g, who, 10);
    }
    {
        let who = g.them;
        give_poison(&mut g, who, 12);
    }
    assert_eq!(run(&mut g), Some(Outcome::Draw));
    assert_eq!(cause(&g, g.me), Some(LossCause::Poison));
    assert_eq!(cause(&g, g.them), Some(LossCause::Poison));
}

#[test]
fn no_life_and_ten_poison_at_once_names_life() {
    let mut g = game();
    {
        let who = g.them;
        give_poison(&mut g, who, 10);
    }
    g.s.board().set_life(g.them, 0);
    assert_eq!(run(&mut g), Some(Outcome::Win(g.me)));
    assert_eq!(cause(&g, g.them), Some(LossCause::Life));
}

#[test]
fn an_unblocked_toxic_creature_gives_poison_besides_its_damage() {
    let mut g = game();
    let attacker = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
    attack(&mut g, &[attacker], None, &[]);
    assert_eq!(poison(&g, g.them), 1);
    assert_eq!(g.s.player(g.them).life(), 18);
}

#[test]
fn toxic_values_on_one_creature_add_up() {
    let mut g = game();
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    let attacker = g.give(g.me, TOXIC_TWO.name, Zone::Battlefield);
    attack(&mut g, &[attacker], None, &[]);
    assert_eq!(poison(&g, g.them), 3);
}

/// "With toxic" in the set of an effect of layer 7 reads what layer 6 made of each creature (see
/// CR 613.1f), whichever entered first: its own toxic, one an effect gave it, and one it lost.
#[test]
fn a_static_ability_finds_creatures_with_toxic_after_layer_six() {
    let mut g = game();
    let toxic = g.give(g.me, TOXIC_TWO.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let powers = |g: &mut Game| {
        g.decide();
        [toxic, bear].map(|slot| (g.s.derived(slot).power, g.s.total_toxic(&g.t, slot)))
    };
    g.give(g.me, PUMPER.name, Zone::Battlefield);
    assert_eq!(powers(&mut g), [(3, 2), (2, 0)]);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert_eq!(powers(&mut g), [(3, 3), (3, 1)]);
    g.give(g.me, ERASER.name, Zone::Battlefield);
    assert_eq!(powers(&mut g), [(2, 0), (2, 0)]);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert_eq!(powers(&mut g), [(3, 1), (3, 1)]);
}

/// The Hive finds the creatures with toxic after each effect of layer 6 that gives or takes toxic,
/// whichever entered first (see CR 613.8b).
#[test]
fn an_effect_of_layer_six_on_creatures_with_toxic_waits_for_those_that_change_toxic() {
    let mut g = game();
    let toxic = g.give(g.me, TOXIC_TWO.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let who = g.them;
    give_poison(&mut g, who, 3);
    let lifelink = |g: &mut Game| {
        g.decide();
        [toxic, bear].map(|slot| g.s.derived(slot).keywords.contains(Keywords::LIFELINK))
    };
    g.give(g.me, HIVE.name, Zone::Battlefield);
    assert_eq!(lifelink(&mut g), [true, false]);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert_eq!(lifelink(&mut g), [true, true]);
    g.give(g.me, ERASER.name, Zone::Battlefield);
    assert_eq!(lifelink(&mut g), [false, false]);
    g.give(g.me, GRANTER.name, Zone::Battlefield);
    assert_eq!(lifelink(&mut g), [true, true]);
}

/// Applies the continuous effects, then puts the permanent in `slot` into its owner's graveyard,
/// and says whether it had toxic just before and by its last known information.
fn toxic_before_and_after_leaving(g: &mut Game, slot: Slot) -> [bool; 2] {
    g.decide();
    let before = g.s.total_toxic(&g.t, slot) != 0;
    let left = g.s.object_ref(slot);
    g.s.record_last_known(&g.t, g.s.permanent_at(slot).unwrap())
        .unwrap();
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(!g.s.is_current(left));
    let row = g.s.last_known(left).expect("the row recorded");
    [before, g.s.had_toxic(&g.t, row)]
}

/// Toxic that a copy exception gave is part of a copy's copiable values (see CR 707.9a), so the
/// copy had it as it last existed, unless it had lost all its abilities.
#[test]
fn a_copy_that_left_had_the_toxic_its_exception_gave() {
    for (excepted, erased, toxic) in [
        (true, false, true),
        (true, true, false),
        (false, false, false),
    ] {
        let mut g = game();
        let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
        if excepted {
            let exception = g.give(g.me, EXCEPTION.name, Zone::Battlefield);
            let source = g.s.copiable(exception).record(&g.t).0;
            let addition = Addition::new(source, FaceIx::FRONT, ExceptIx::new(0));
            let values = g.s.copiable(bear).with_addition(addition).unwrap();
            let permanent = g.s.permanent_at(bear).unwrap();
            let forever = crate::facade::state::Duration::Indefinite;
            g.s.become_copy(&g.t, source, permanent, values, forever)
                .unwrap();
        }
        if erased {
            g.give(g.me, ERASER.name, Zone::Battlefield);
        }
        assert_eq!(
            toxic_before_and_after_leaving(&mut g, bear),
            [toxic; 2],
            "excepted: {excepted}, erased: {erased}"
        );
    }
}

/// A merged permanent has the toxic of a card under its top one (see CR 702.140e), on the
/// battlefield and as it last existed, unless it had lost all its abilities.
#[test]
fn a_merged_permanent_has_the_toxic_of_a_card_under_its_top_card() {
    for (erased, toxic) in [(false, true), (true, false)] {
        let mut g = game();
        let under = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
        let top = g.give(g.me, MUTATOR.name, Zone::Hand);
        g.s.board().place(top, Zone::Stack).unwrap();
        let card = g.s.spell(g.s.object_ref(top)).unwrap();
        let onto = g.s.permanent_at(under).unwrap();
        g.s.merge(&mut Sink::off(), card, FaceIx::FRONT, onto, true)
            .unwrap();
        assert_eq!(g.s.name(&g.t, under), MUTATOR.name);
        if erased {
            g.give(g.me, ERASER.name, Zone::Battlefield);
        }
        assert_eq!(
            toxic_before_and_after_leaving(&mut g, under),
            [toxic; 2],
            "erased: {erased}"
        );
    }
}

/// A player's counters mark the layer results stale only while a static ability compares them.
#[test]
fn a_players_counters_are_a_layer_input_only_while_an_ability_reads_them() {
    let mut g = game();
    let toxic = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
    let who = g.them;
    g.decide();
    give_poison(&mut g, who, 2);
    assert!(!g.s.is_derived_stale());
    g.give(g.me, HIVE.name, Zone::Battlefield);
    g.decide();
    let lifelink = |g: &Game| g.s.derived(toxic).keywords.contains(Keywords::LIFELINK);
    assert!(!lifelink(&g));
    give_poison(&mut g, who, 1);
    assert!(g.s.is_derived_stale());
    g.decide();
    assert!(lifelink(&g));
    g.s.remove_player_counters(who, POISON, 1);
    assert!(g.s.is_derived_stale());
    g.decide();
    assert!(!lifelink(&g));
}

#[test]
fn a_blocked_toxic_creature_gives_no_poison() {
    let mut g = game();
    let attacker = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
    let blocker = g.give(g.them, BEAR.name, Zone::Battlefield);
    attack(&mut g, &[attacker], None, &[blocker]);
    assert_eq!(poison(&g, g.them), 0);
}

#[test]
fn toxic_damage_to_a_planeswalker_gives_no_poison() {
    let mut g = game();
    let attacker = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
    let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
    attack(&mut g, &[attacker], Some(walker), &[]);
    assert_eq!(g.s.object(walker).counters().loyalty, 3);
    assert_eq!(poison(&g, g.them), 0);
}

#[test]
fn noncombat_damage_from_a_toxic_creature_gives_no_poison() {
    let mut g = game();
    let source = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(
        &mut g.s,
        &g.t,
        &mut crate::facade::replacement::event::Sink::off(),
    )
    .unwrap();
    let source = g.s.object_ref(source);
    let mut deal = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let to = Recipient::Player(g.them);
    assert_eq!(damage::deal(&mut deal, source, to, 2, false).unwrap(), 2);
    assert_eq!(poison(&g, g.them), 0);
}

#[test]
fn damage_prevented_in_part_still_gives_all_of_toxic_and_prevented_in_full_none() {
    for (shields, dealt, poisoned) in [(1, 1, 2), (2, 0, 0)] {
        let mut g = game();
        let ward = g.give(g.them, WARD.name, Zone::Battlefield);
        let attacker = g.give(g.me, TOXIC_TWO.name, Zone::Battlefield);
        // The defender shields themselves in the attacker's main phase.
        g.s.board().set_priority(g.them);
        for _ in 0..shields {
            g.pick(Opt::Activate {
                slot: ward,
                ability: ObjectAbility::own(0),
            });
            g.pass_both();
            g.s.board().set_priority(g.them);
        }
        g.s.board().set_priority(g.me);
        attack(&mut g, &[attacker], None, &[]);
        assert_eq!(g.s.player(g.them).life(), 20 - dealt, "{shields} shields");
        assert_eq!(poison(&g, g.them), poisoned, "{shields} shields");
    }
}

#[test]
fn a_double_striker_with_toxic_gives_poison_with_each_strike() {
    let mut g = game();
    let attacker = g.give(g.me, DOUBLE.name, Zone::Battlefield);
    attack(&mut g, &[attacker], None, &[]);
    assert_eq!(poison(&g, g.them), 2);
    assert_eq!(g.s.player(g.them).life(), 16);
}

#[test]
fn toxic_gives_the_tenth_counter_and_the_next_check_ends_the_game() {
    let mut g = game();
    {
        let who = g.them;
        give_poison(&mut g, who, 9);
    }
    let attacker = g.give(g.me, TOXIC_ONE.name, Zone::Battlefield);
    attack(&mut g, &[attacker], None, &[]);
    assert_eq!(g.s.outcome(), Some(Outcome::Win(g.me)));
    assert_eq!(cause(&g, g.them), Some(LossCause::Poison));
}

#[test]
fn a_toxic_card_sets_the_capabilities_that_read_it() {
    let g = game();
    assert!(g.t.can(crate::facade::table::Capability::DamageKeywords));
    assert!(g.t.can(crate::facade::table::Capability::PlayerCounters));
}
