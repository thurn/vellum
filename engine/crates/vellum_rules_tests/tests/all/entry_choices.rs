//! Devour, exploit and fabricate, with test-only cards: the choices each asks as its creature
//! enters or its enters trigger resolves, and what those choices make happen. And a word that each
//! player chooses as a permanent enters ([`ChosenKind::WordOfEach`]).
//!
//! Implements: none. Exercises CR 702.82 (devour), CR 702.110 (exploit) and CR 702.123
//! (fabricate).

use vellum_card::prelude::*;
use vellum_card::{KeywordEffect, Replacement, Rewrite, Subject};

use super::LAND;
use super::cast::Game;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);

static GAIN_ONE: Effect = gain_life(Players::You, 1);
static GAIN_TWO: Effect = gain_life(Players::You, 2);
static GAIN_THREE: Effect = gain_life(Players::You, 3);

/// A 1/1 with "When this creature dies, you gain 1 life."
static MOURNED: CardDef = card(
    "Test Mourned",
    &[Face {
        abilities: &[Ability::triggered(&Trigger::DIES).effect(&GAIN_ONE)],
        ..creature(1, 1)
    }],
);

/// A 0/1 with devour 2.
static DEVOURER: CardDef = card(
    "Test Devourer",
    &[Face {
        abilities: &[Ability::devour(2)],
        ..creature(0, 1)
    }],
);

static GAIN_DEVOURED: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Devoured(Objects::This),
};

/// A 0/1 with devour 1 and "When this creature enters, you gain life equal to the number of
/// creatures it devoured", as Skullmulcher draws a card for each.
static GLUTTON: CardDef = card(
    "Test Glutton",
    &[Face {
        abilities: &[Ability::devour(1), when_enters(&GAIN_DEVOURED)],
        ..creature(0, 1)
    }],
);

/// A 2/2 with exploit and "When this creature exploits a creature, you gain 2 life", the shape
/// of Sidisi, Undead Vizier.
static EXPLOITER: CardDef = card(
    "Test Exploiter",
    &[Face {
        abilities: &[
            Ability::exploit(),
            Ability::triggered(&Trigger::of(TriggerEvent::Exploits, Subject::This))
                .effect(&GAIN_TWO),
        ],
        ..creature(2, 2)
    }],
);

static CREATURES_YOU_CONTROL: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: creature_you_control(),
};
static OTHER_CREATURES_YOU_CONTROL: Objects = Objects::Other(&CREATURES_YOU_CONTROL);

/// The shape of Colonel Autumn: "Other creatures you control have exploit. Whenever a
/// creature you control exploits a creature, you gain 3 life."
static COLONEL: CardDef = card(
    "Test Colonel",
    &[Face {
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: OTHER_CREATURES_YOU_CONTROL,
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
            Ability::triggered(&Trigger::of(
                TriggerEvent::Exploits,
                Subject::A(creature_you_control()),
            ))
            .effect(&GAIN_THREE),
        ],
        grants: &[Ability::exploit()],
        ..creature(2, 2)
    }],
);

static SERVO: CardDef = card(
    "Test Servo",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

static FABRICATE_TWO: Effect = Effect::Keyword(&KeywordEffect::Fabricate {
    count: 2,
    token: &SERVO,
});

/// A 1/1 with fabricate 2.
static FABRICATOR: CardDef = card(
    "Test Fabricator",
    &[Face {
        abilities: &[when_enters(&FABRICATE_TWO)],
        ..creature(1, 1)
    }],
)
.creating(&[&SERVO]);

/// Hardened Scales' replacement: "If one or more +1/+1 counters would be put on a creature you
/// control, that many plus one +1/+1 counters are put on it instead."
static SCALES: CardDef = card(
    "Test Scales",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &creature_you_control(),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        ))],
        ..Face::EMPTY
    }],
);

/// A free instant: "Return target creature to its owner's hand."
static BOUNCE: CardDef = card(
    "Test Bounce",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&return_to_hand(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &MOURNED,
    &DEVOURER,
    &GLUTTON,
    &EXPLOITER,
    &COLONEL,
    &FABRICATOR,
    &SCALES,
    &BOUNCE,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Mourned"),
    (1, "Test Devourer"),
    (1, "Test Glutton"),
    (1, "Test Exploiter"),
    (1, "Test Colonel"),
    (1, "Test Fabricator"),
    (1, "Test Scales"),
    (1, "Test Bounce"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the card named `name` from `me`'s hand and passes until it resolves or asks.
fn cast(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(super::cast::cast(slot));
    g.pass_both();
    slot
}

/// The permanent named `name` on the battlefield.
fn permanent(g: &Game, name: &str) -> Slot {
    g.s.battlefield()
        .iter()
        .copied()
        .find(|&slot| g.s.definition_name(&g.t, slot) == name)
        .unwrap_or_else(|| panic!("{name} is not on the battlefield"))
}

fn count_named(g: &Game, name: &str) -> usize {
    g.s.battlefield()
        .iter()
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
        .count()
}

fn plus_ones(g: &Game, slot: Slot) -> u32 {
    g.s.counters_of(slot, CounterKind::PlusOne).into()
}

fn life(g: &Game) -> i64 {
    g.s.player(g.me).life().into()
}

/// The open sacrifice question, which must be a pick of any number or of up to one.
fn sacrifice_question(g: &mut Game) -> crate::facade::Decision {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::Sacrifice, "{d:?}");
    d
}

/// The first object the open sacrifice question offers. Identical creatures are offered as
/// one option, so a test picks whichever of them is shown.
fn offered(g: &mut Game) -> Slot {
    let d = sacrifice_question(g);
    (0..d.len())
        .find_map(
            |i| match d.candidates.option(crate::facade::Choice(i as u16)) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            },
        )
        .unwrap_or_else(|| panic!("no object offered: {d:?}"))
}

/// Sacrifices `n` of the offered creatures, one at a time, then ends the question if it asks
/// again.
fn sacrifice(g: &mut Game, n: usize) {
    for _ in 0..n {
        let slot = offered(g);
        g.pick(Opt::Object(slot));
    }
    let d = g.current();
    if d.kind == DecisionKind::ChooseUpTo {
        g.pick(Opt::Done);
    }
}

#[test]
fn devour_two_sacrificing_three_creatures_enters_with_six_counters() {
    let mut g = game();
    let bears: Vec<Slot> = (0..3)
        .map(|_| g.give(g.me, BEAR.name, Zone::Battlefield))
        .collect();
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    let spell = cast(&mut g, DEVOURER.name);

    let d = sacrifice_question(&mut g);
    // Identical creatures are offered as one option that can be picked again.
    assert_eq!(d.len(), 2, "Done and one of my identical bears: {d:?}");
    assert_eq!(d.prompt.most, 3, "{d:?}");
    for slot in [theirs, spell] {
        assert!(
            super::cast::index_of(&d, Opt::Object(slot)).is_none(),
            "neither their creature nor the devouring creature itself is offered: {d:?}"
        );
    }
    for _ in 0..3 {
        let bear = offered(&mut g);
        assert!(bears.contains(&bear));
        g.pick(Opt::Object(bear));
    }

    let devourer = permanent(&g, DEVOURER.name);
    assert_eq!(plus_ones(&g, devourer), 6);
    assert_eq!(count_named(&g, BEAR.name), 1, "only theirs is left");
    assert_eq!(
        g.s.devoured_of(devourer),
        3,
        "a card of the game reads the number, and this creature may become a copy of that card"
    );
}

#[test]
fn devour_remembers_how_many_it_devoured_for_a_face_that_reads_it() {
    let mut g = game();
    g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let before = life(&g);
    cast(&mut g, GLUTTON.name);
    sacrifice(&mut g, 2);
    let glutton = permanent(&g, GLUTTON.name);
    assert_eq!(plus_ones(&g, glutton), 2);
    assert_eq!(g.s.devoured_of(glutton), 2);
    g.pass_both();
    assert_eq!(life(&g), before + 2);
}

#[test]
fn devour_sacrificing_none_enters_with_no_counters_and_no_memo() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let before = life(&g);
    cast(&mut g, GLUTTON.name);
    sacrifice_question(&mut g);
    g.pick(Opt::Done);
    let glutton = permanent(&g, GLUTTON.name);
    assert_eq!(plus_ones(&g, glutton), 0);
    assert_eq!(g.s.memos(glutton).iter().count(), 0);
    assert_eq!(permanent(&g, BEAR.name), bear);
    g.pass_both();
    assert_eq!(life(&g), before);
}

#[test]
fn devour_with_nothing_to_sacrifice_asks_nothing() {
    let mut g = game();
    cast(&mut g, DEVOURER.name);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(plus_ones(&g, permanent(&g, DEVOURER.name)), 0);
}

#[test]
fn creatures_sacrificed_to_devour_trigger_their_dies_abilities() {
    let mut g = game();
    g.give(g.me, MOURNED.name, Zone::Battlefield);
    g.give(g.me, MOURNED.name, Zone::Battlefield);
    let before = life(&g);
    cast(&mut g, DEVOURER.name);
    sacrifice(&mut g, 2);
    assert_eq!(g.s.stack().len(), 2, "two dies triggers");
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), before + 2);
    assert_eq!(plus_ones(&g, permanent(&g, DEVOURER.name)), 4);
}

#[test]
fn exploit_sacrificing_another_creature_triggers_when_it_exploits() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let before = life(&g);
    cast(&mut g, EXPLOITER.name);
    g.pass_both();
    let d = sacrifice_question(&mut g);
    assert_eq!(d.prompt.most, 1, "{d:?}");
    g.pick(Opt::Object(bear));
    assert_eq!(count_named(&g, BEAR.name), 0);
    assert_eq!(g.s.stack().len(), 1, "the exploits trigger");
    g.pass_both();
    assert_eq!(life(&g), before + 2);
}

#[test]
fn an_exploit_creature_that_sacrifices_itself_still_triggers_its_ability() {
    let mut g = game();
    let before = life(&g);
    cast(&mut g, EXPLOITER.name);
    g.pass_both();
    sacrifice_question(&mut g);
    let exploiter = permanent(&g, EXPLOITER.name);
    g.pick(Opt::Object(exploiter));
    assert_eq!(count_named(&g, EXPLOITER.name), 0);
    assert_eq!(g.s.stack().len(), 1, "the exploits trigger");
    g.pass_both();
    assert_eq!(life(&g), before + 2);
}

#[test]
fn declining_to_exploit_triggers_nothing() {
    let mut g = game();
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let before = life(&g);
    cast(&mut g, EXPLOITER.name);
    g.pass_both();
    sacrifice_question(&mut g);
    g.pick(Opt::Done);
    assert!(g.s.stack().is_empty());
    assert_eq!(count_named(&g, BEAR.name), 1);
    assert_eq!(life(&g), before);
}

#[test]
fn a_creature_given_exploit_triggers_the_granting_permanents_ability() {
    let mut g = game();
    g.give(g.me, COLONEL.name, Zone::Battlefield);
    let mourned = g.give(g.me, MOURNED.name, Zone::Battlefield);
    let before = life(&g);
    cast(&mut g, BEAR.name);
    // The bear's granted exploit trigger.
    g.pass_both();
    sacrifice_question(&mut g);
    g.pick(Opt::Object(mourned));
    // The dies trigger and the colonel's exploits trigger, put on the stack in either order.
    assert_eq!(g.current().kind, DecisionKind::TriggerOrder);
    g.choose(crate::facade::Choice(0));
    assert_eq!(g.s.stack().len(), 2, "{:?}", g.s.stack());
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), before + 1 + 3);
}

#[test]
fn fabricate_asks_and_yes_puts_the_counters() {
    let mut g = game();
    cast(&mut g, FABRICATOR.name);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::Fabricate);
    g.pick(Opt::Yes);
    assert_eq!(plus_ones(&g, permanent(&g, FABRICATOR.name)), 2);
    assert_eq!(count_named(&g, SERVO.name), 0);
}

#[test]
fn fabricate_no_creates_the_servos() {
    let mut g = game();
    cast(&mut g, FABRICATOR.name);
    g.pass_both();
    g.pick(Opt::No);
    assert_eq!(plus_ones(&g, permanent(&g, FABRICATOR.name)), 0);
    assert_eq!(count_named(&g, SERVO.name), 2);
}

#[test]
fn fabricate_whose_creature_was_bounced_creates_the_servos_without_asking() {
    let mut g = game();
    cast(&mut g, FABRICATOR.name);
    assert_eq!(g.s.stack().len(), 1, "the fabricate trigger");
    let bounce = g.give(g.me, BOUNCE.name, Zone::Hand);
    // The fabricator is the only creature, so the bounce targets it without asking.
    g.pick(super::cast::cast(bounce));
    g.pass_both();
    assert_eq!(count_named(&g, FABRICATOR.name), 0);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(count_named(&g, SERVO.name), 2);
}

#[test]
fn fabricate_counters_meet_a_counter_replacement_once() {
    let mut g = game();
    g.give(g.me, SCALES.name, Zone::Battlefield);
    cast(&mut g, FABRICATOR.name);
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(
        plus_ones(&g, permanent(&g, FABRICATOR.name)),
        3,
        "two counters, plus one from the replacement, applied once"
    );
}

/// In a game whose only card that asks as it enters is the devouring one, the devour spell
/// still asks as it resolves. The other tests' table has a counter replacement, which lets
/// every resolution ask, so they could not catch a resolution that never offers the choice.
#[test]
fn devour_asks_in_a_game_with_no_other_question() {
    static ONLY_DEVOUR: CardTable = CardTable::new(&[&LAND, &BEAR, &DEVOURER]);
    const DECK: &Decklist = &[(30, "Test Land"), (4, "Test Bear"), (1, "Test Devourer")];
    let mut g = Game::with(&ONLY_DEVOUR, DECK, Profile::EXACT);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    cast(&mut g, DEVOURER.name);
    sacrifice(&mut g, 1);
    assert_eq!(plus_ones(&g, permanent(&g, DEVOURER.name)), 2);
}

mod word_of_each {
    use super::*;
    use crate::facade::ids::Seat;
    use crate::facade::state::Zone;

    const fn anthem(place: u8) -> Objects {
        const WAR: Filter = Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::WhoChose(0)),
        ]);
        const PEACE: Filter = Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::WhoChose(1)),
        ]);
        Objects::All {
            zone: Zone::Battlefield,
            filter: if place == 0 { WAR } else { PEACE },
        }
    }

    /// "Flash. As this enters, each player chooses war or peace. Creatures controlled by players who
    /// chose war get +3/+0. Creatures controlled by players who chose peace get +0/+3."
    static STRIFE: CardDef = card(
        "Test Strife",
        &[Face {
            types: Types::ENCHANTMENT,
            keywords: Keywords::FLASH,
            has_mana_cost: true,
            anchors: &["war", "peace"],
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::WordOfEach)),
                Ability::static_ability(&LayerSpec {
                    affected: anthem(0),
                    condition: None,
                    modifications: &[Modification::ModifyPt(3, 0)],
                }),
                Ability::static_ability(&LayerSpec {
                    affected: anthem(1),
                    condition: None,
                    modifications: &[Modification::ModifyPt(0, 3)],
                }),
            ],
            ..Face::EMPTY
        }],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &STRIFE]);
    const DECK: &Decklist = &[(30, LAND.name), (10, BEAR.name), (4, STRIFE.name)];

    /// `caster` casts a Strife in the turn of `g.me`, and it asks its first question.
    fn enters(g: &mut Game, caster: Seat) -> Slot {
        let strife = g.give(caster, STRIFE.name, Zone::Hand);
        g.main(g.me);
        if caster != g.me {
            g.choose(crate::facade::Choice(0));
        }
        g.pick(crate::cast::cast(strife));
        g.pass_both();
        strife
    }

    /// The game's number for the word at `place`.
    fn choose(g: &mut Game, player: Seat, place: u8) {
        let d = g.current();
        assert_eq!((d.prompt.purpose, d.player), (Purpose::Anchor, player));
        assert_eq!(d.len(), 2, "{d:?}");
        g.pick(Opt::Number(place));
    }

    fn pt(g: &mut Game, slot: Slot) -> (i8, i8) {
        g.current();
        let d = g.s.derived(slot);
        (d.power, d.toughness)
    }

    /// See CR 101.4: the active player chooses first, whoever controls the permanent. The bonus
    /// follows the player who controls a creature now, two permanents keep their own choices, and it
    /// ends as the permanent leaves.
    #[test]
    fn each_player_chooses_from_the_active_player_on() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let mine = g.give(me, BEAR.name, Zone::Battlefield);
        let theirs = g.give(them, BEAR.name, Zone::Battlefield);
        let first = enters(&mut g, them);
        choose(&mut g, me, 0);
        choose(&mut g, them, 1);
        assert_eq!(pt(&mut g, mine), (5, 2));
        assert_eq!(pt(&mut g, theirs), (2, 5));
        enters(&mut g, me);
        choose(&mut g, me, 1);
        choose(&mut g, them, 1);
        assert_eq!(pt(&mut g, mine), (5, 5));
        assert_eq!(pt(&mut g, theirs), (2, 8));
        g.s.board().set_controller(theirs, me);
        assert_eq!(pt(&mut g, theirs), (5, 5));
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            first,
            Zone::Graveyard,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
        assert_eq!(pt(&mut g, mine), (2, 5));
    }

    /// One put onto the battlefield without the choice, as a permanent that became a copy, gives
    /// nobody a bonus (see CR 607.2d).
    #[test]
    fn a_permanent_that_never_asked_gives_no_bonus() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
        g.give(g.me, STRIFE.name, Zone::Battlefield);
        assert_eq!(pt(&mut g, mine), (2, 2));
    }
}

/// Text changes applied to a spell on the stack change which basic land types or colors it offers
/// when it enters (see CR 400.7a, CR 612.1).
mod text_change_entry {
    use super::*;
    use crate::facade::state::{Continuous, Duration, StackItem, Zone};
    use vellum_card::{Subtype, TextWord};
    use vellum_kernel::chosen::BASIC_LAND_TYPES;

    static ISLAND_OR_SWAMP: Filter = Filter::AnyOf(&[
        Filter::Subtype(Subtype::Island),
        Filter::Subtype(Subtype::Swamp),
    ]);
    static BLACK_OR_RED: Filter = Filter::Colors(Colors::BLACK.union(Colors::RED));

    /// "As this enchantment enters, choose Island or Swamp." (like Roots of Life)
    static ROOTS: CardDef = card(
        "Test Roots",
        &[Face {
            types: Types::ENCHANTMENT,
            has_mana_cost: true,
            abilities: &[Ability::replacing(&Replacement::choose_as_enters_among(
                ChosenKind::BasicLandType,
                &ISLAND_OR_SWAMP,
            ))],
            ..Face::EMPTY
        }],
    );

    /// "As this enchantment enters, choose black or red." (like Mangara's Equity)
    static EQUITY: CardDef = card(
        "Test Equity",
        &[Face {
            types: Types::ENCHANTMENT,
            has_mana_cost: true,
            abilities: &[Ability::replacing(&Replacement::choose_as_enters_among(
                ChosenKind::Color,
                &BLACK_OR_RED,
            ))],
            ..Face::EMPTY
        }],
    );

    static CARDS: CardTable = CardTable::new(&[&LAND, &ROOTS, &EQUITY]);
    const DECK: &Decklist = &[(30, LAND.name), (4, ROOTS.name), (4, EQUITY.name)];

    fn cast_with_text_change(g: &mut Game, name: &str, change: vellum_card::TextChange) {
        g.main(g.me);
        let card = g.give(g.me, name, Zone::Hand);
        g.pick(crate::cast::cast(card));
        let StackItem::Spell { object, .. } = g.s.stack()[g.s.stack().len() - 1].item else {
            panic!("expected spell on stack");
        };
        let (s, t) = (&mut g.s, &g.t);
        let source = s.definition(object.slot).record(t).0;
        s.start_effect(
            source,
            Continuous::Text(object, change),
            Duration::Indefinite,
        )
        .unwrap();
        g.pass_both();
    }

    fn offered_numbers(g: &mut Game, purpose: Purpose) -> Vec<u8> {
        let d = g.current();
        assert_eq!(d.prompt.purpose, purpose, "{d:?}");
        (0..d.len())
            .map(
                |i| match d.candidates.option(crate::facade::Choice(i as u16)) {
                    Some(Opt::Number(n)) => n,
                    other => panic!("expected Opt::Number, got {other:?}"),
                },
            )
            .collect()
    }

    #[test]
    fn magical_hack_changes_offered_basic_land_types() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let change = TextWord::LandType(Subtype::Island)
            .to(TextWord::LandType(Subtype::Forest))
            .unwrap();
        cast_with_text_change(&mut g, ROOTS.name, change);
        let offered: Vec<&str> = offered_numbers(&mut g, Purpose::BasicLandType)
            .into_iter()
            .map(|n| BASIC_LAND_TYPES[usize::from(n)])
            .collect();
        assert_eq!(offered, vec!["Swamp", "Forest"]);
    }

    #[test]
    fn sleight_of_mind_changes_offered_colors() {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let change = TextWord::Color(Colors::BLACK)
            .to(TextWord::Color(Colors::GREEN))
            .unwrap();
        cast_with_text_change(&mut g, EQUITY.name, change);
        let offered: Vec<Colors> = offered_numbers(&mut g, Purpose::Color)
            .into_iter()
            .map(|n| Colors::EACH[usize::from(n)])
            .collect();
        assert_eq!(offered, vec![Colors::RED, Colors::GREEN]);
    }
}
