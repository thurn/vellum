//! One stack entry that stands for many alike copies of a spell, or for many alike triggered
//! abilities: each of them that targets a player or permanent triggers "becomes the target"
//! abilities (see CR 603.2c), and each such trigger counters one of them, or is paid for one.
//!
//! The same game is played in `Small`, which has an entry for each, and in `Large`, with few
//! enough to have an entry each and with too many.

use vellum_card::effect::build::{controller_of, counter, gain_life, lose_life, unless, you};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Face, Filter, ManaCost, Objects, Players, Subject,
    TargetSpec, Trigger, TriggerEvent, Types,
};
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::trackers::Count;
use vellum_rules::game::Game;
use vellum_rules::zones::tokens;

use super::LAND;
use crate::facade::ids::Seat;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, ConcreteLayout, Decision, DecisionKind, Decklist, GameTable, Large, Layout,
    Opt, Profile, Replay, Scratch, Small, State, Step, TurnStep, apply, next,
};

const ME: Seat = Seat::P0;
const THEM: Seat = Seat::P1;

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::ENCHANTMENT).abilities(abilities)
}

/// "Choose any target. Each opponent loses 1 life. Storm." Each copy that resolves takes 1 life,
/// whatever it targets.
static VOLLEY: CardDef = card(
    "Test Volley",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::any_target())
                .effect(&lose_life(Players::EachOpponent, 1)),
            Ability::storm(),
        ]),
);

/// "Whenever a creature you control enters, target player loses 1 life."
static HERALD: CardDef = CardDef {
    tokens: &[&SOLDIER],
    ..card(
        "Test Herald",
        &enchantment(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))
        .target(&TargetSpec::player())
        .effect(&lose_life(Players::Target(vellum_card::SpecIx::new(0)), 1))]),
    )
};

static SOLDIER: CardDef = card(
    "Test Soldier Token",
    &Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1),
);

static YOU_ARE_TARGETED: Trigger =
    Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY.whose(Players::EachOpponent);

/// "Whenever you become the target of a spell or ability an opponent controls, you gain 10 life."
static SENTINEL: CardDef = card(
    "Test Sentinel",
    &enchantment(&[Ability::triggered(&YOU_ARE_TARGETED).effect(&gain_life(you(), 10))]),
);

/// "Whenever you and/or at least one permanent you control becomes the target of a spell or ability
/// an opponent controls, you gain 10 life."
static LEYLINE: CardDef = card(
    "Test Leyline",
    &enchantment(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::BecomesTargetOfSpellOrAbility,
                Subject::A(Filter::Whose(&Players::You)),
            )
            .whose(Players::EachOpponent)
            .or_you()
        },
    )
    .effect(&gain_life(you(), 10))]),
);

/// "Whenever you become the target of a spell or ability an opponent controls, counter that spell or
/// ability unless its controller pays 1 life."
static TOLL: CardDef = card(
    "Test Toll",
    &enchantment(&[Ability::triggered(&YOU_ARE_TARGETED).effect(&unless(
        &counter(Objects::TriggeredOn),
        controller_of(Objects::TriggeredOn),
        Cost::part(&CostPart::Life(1)),
    ))]),
);

/// "Ward—Pay 1 life."
static WARDED: CardDef = card(
    "Test Warded",
    &Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::ward(Cost::part(&CostPart::Life(1)))]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &VOLLEY, &HERALD, &SOLDIER, &SENTINEL, &LEYLINE, &TOLL, &WARDED,
]);

const DECK: &Decklist = &[
    (36, "Test Land"),
    (4, "Test Volley"),
    (4, "Test Herald"),
    (4, "Test Sentinel"),
    (4, "Test Leyline"),
    (4, "Test Toll"),
    (4, "Test Warded"),
];

/// What `THEM` starts with, more than the copies of any test take.
const LIFE: i16 = 1000;

struct Table<L: Layout> {
    t: GameTable,
    s: State<L>,
    x: Scratch<L>,
}

impl<L: ConcreteLayout> Table<L> {
    /// `ME`'s main phase, with `guard` on `THEM`'s battlefield.
    fn new(guard: &CardDef) -> (Self, L::Slot) {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
        let s = State::<L>::deal(&t, 11, Profile::EXACT).unwrap();
        let x = Scratch::new();
        let mut g = Self { t, s, x };
        loop {
            let d = g.decide();
            if d.kind == DecisionKind::Priority
                && d.player == ME
                && g.s.turn().active() == ME
                && g.s.turn().step() == TurnStep::PrecombatMain
            {
                break;
            }
            g.answer(Choice(0));
        }
        g.s.board().set_life(THEM, L::Life::from(LIFE));
        let guard = g.put(THEM, guard, Zone::Battlefield);
        (g, guard)
    }

    fn put(&mut self, player: Seat, def: &CardDef, zone: Zone) -> L::Slot {
        let cards = self.s.zone(ZoneKey::Of(player, Zone::Library))
            | self.s.zone(ZoneKey::Of(player, Zone::Hand));
        let slot = crate::fixture_slots(cards)
            .find(|&slot| self.s.definition_name(&self.t, slot) == def.name)
            .expect("a card of that name");
        self.s.board().place(slot, zone).unwrap();
        slot
    }

    fn decide(&mut self) -> Decision<L> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
        }
    }

    fn answer(&mut self, choice: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    fn pick(&mut self, d: &Decision<L>, wanted: impl Fn(Opt<L>) -> bool) {
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&i| d.candidates.option(i).is_some_and(&wanted))
            .unwrap_or_else(|| panic!("not offered in {d:?}"));
        self.answer(choice);
    }

    /// Plays until the stack is empty. Whatever asks for a target gets `target`, and `ME` pays for
    /// the first `paid` triggers that ask. Says how many asked.
    fn settle(&mut self, target: Opt<L>, paid: usize) -> usize {
        let mut asked = 0;
        loop {
            let d = self.decide();
            match d.kind {
                DecisionKind::Priority
                    if self.s.stack().is_empty() && self.s.triggers().is_empty() =>
                {
                    self.s.check_invariants(&self.t).unwrap();
                    return asked;
                }
                DecisionKind::Priority => self.pick(&d, |opt| opt == Opt::Pass),
                DecisionKind::Target => self.pick(&d, |opt| opt == target),
                DecisionKind::YesNo => {
                    assert_eq!(d.player, ME);
                    asked += 1;
                    let answer = if asked <= paid { Opt::Yes } else { Opt::No };
                    self.pick(&d, |opt| opt == answer);
                }
                _ => self.answer(Choice(0)),
            }
        }
    }

    /// `ME` casts the storm spell, which gets `copies` copies.
    fn cast(&mut self, copies: u64) {
        for _ in 0..copies {
            self.s.count(&self.t, Count::SpellsCast, ME).unwrap();
        }
        let spell = self.put(ME, &VOLLEY, Zone::Hand);
        let d = self.decide();
        self.pick(
            &d,
            |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
        );
    }

    /// `number` creatures enter together under `ME`'s control, each of which triggers `HERALD`.
    fn herald(&mut self, number: u8) {
        self.put(ME, &HERALD, Zone::Battlefield);
        let what = tokens::predefined(&self.t, &SOLDIER);
        let mut game = Game::new(&mut self.s, &self.t, &mut self.x.events);
        tokens::create(
            &mut game,
            ME,
            what,
            L::Count::from(number),
            tokens::TokenEntry::default(),
        )
        .unwrap();
    }

    /// How far the life of `THEM` is above what they started with.
    fn gained(&self) -> i64 {
        self.s.player(THEM).life().to_i64() - i64::from(LIFE)
    }
}

/// The spell and each of its `copies` copies, which all target the player, trigger each guard once.
fn each_copy_triggers<L: ConcreteLayout>(copies: u64) {
    for guard in [&SENTINEL, &LEYLINE] {
        let (mut g, _) = Table::<L>::new(guard);
        g.cast(copies);
        g.settle(Opt::Player(THEM), 0);
        let spells = i64::try_from(copies).unwrap() + 1;
        assert_eq!(g.gained(), 9 * spells, "{} at {copies}", guard.name);
    }
}

#[test]
fn each_copy_of_a_spell_makes_the_player_a_target() {
    each_copy_triggers::<Small>(2);
    each_copy_triggers::<Large>(2);
    each_copy_triggers::<Large>(100);
}

/// Three of the spell and its `copies` copies are paid for, and the others are countered.
fn each_copy_is_paid_for<L: ConcreteLayout>(copies: u64) {
    for guard in [&TOLL, &WARDED] {
        let (mut g, permanent) = Table::<L>::new(guard);
        let target = if std::ptr::eq(guard, &raw const WARDED) {
            Opt::Object(permanent)
        } else {
            Opt::Player(THEM)
        };
        g.cast(copies);
        let asked = g.settle(target, 3);
        let name = guard.name;
        assert_eq!(asked as u64, copies + 1, "{name} at {copies}");
        assert_eq!(g.gained(), -3, "{name} at {copies}");
        assert_eq!(g.s.player(ME).life().to_i64(), 20 - 3, "{name} at {copies}");
    }
}

#[test]
fn each_copy_of_a_spell_is_countered_or_paid_for_by_itself() {
    each_copy_is_paid_for::<Small>(4);
    each_copy_is_paid_for::<Large>(4);
    each_copy_is_paid_for::<Large>(100);
}

/// `number` alike triggered abilities target the player, as the copies of a spell do.
fn each_ability_triggers<L: ConcreteLayout>(number: u8) {
    let total = i64::from(number);
    let (mut g, _) = Table::<L>::new(&SENTINEL);
    g.herald(number);
    g.settle(Opt::Player(THEM), 0);
    assert_eq!(g.gained(), 9 * total, "at {number}");

    let (mut g, _) = Table::<L>::new(&TOLL);
    g.herald(number);
    let asked = g.settle(Opt::Player(THEM), 3);
    assert_eq!(asked, usize::from(number));
    assert_eq!(g.gained(), -3, "at {number}");
}

#[test]
fn each_triggered_ability_of_a_batch_makes_the_player_a_target() {
    each_ability_triggers::<Small>(4);
    each_ability_triggers::<Large>(4);
    each_ability_triggers::<Large>(100);
}

/// A hundred copies share one entry, and the triggers they cause wait together as one batch.
#[test]
fn the_triggers_of_a_batch_of_copies_wait_together() {
    let (mut g, _) = Table::<Large>::new(&SENTINEL);
    g.cast(100);
    while (g.s.stack().last()).is_none_or(|top| top.batch.count() < 100) {
        let d = g.decide();
        match d.kind {
            DecisionKind::Target => g.pick(&d, |opt| opt == Opt::Player(THEM)),
            _ => g.pick(&d, |opt| opt == Opt::Pass),
        }
    }
    let waiting: Vec<u64> = (g.s.triggers().iter())
        .map(|trigger| trigger.batch.count())
        .collect();
    assert_eq!(waiting, [100]);
}
