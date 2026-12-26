//! Triggers on damage that a stack of identical tokens deals or is dealt in `State<Large>`: each
//! token is a creature of its own, whichever slot it shares ([CR 603.2c]): "it can trigger
//! repeatedly if one event contains multiple occurrences."
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use crate::Other as _;
use vellum_card::effect::build::{gain_life, grant_trigger_about, you};
use vellum_card::{
    Ability, AbilityIx, CardDef, Dealing, DealtTo, Duration, Face, FaceIx, Filter, Players, SpecIx,
    Subject, TargetSpec, Trigger, Types,
};
use vellum_kernel::event::Sink;
use vellum_kernel::format::Format;
use vellum_kernel::ids::{LargeCardIx, LargeSlot, Seat, SlotId};
use vellum_kernel::query::Copiable;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::state::{AbilityRef, TriggeredAbility, Zone};

use crate::facade::replacement::event::Recipient;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Large, Profile, Scratch, State};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

static SOLDIER: CardDef = vellum_card::definition::card(
    "Soldier Token",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);

static LAND: CardDef = CardDef {
    tokens: &[&SOLDIER],
    ..vellum_card::definition::card("Plains", &[Face::EMPTY.types(Types::LAND)])
};

/// "Whenever a source you control deals noncombat damage to a creature equal to that creature's
/// toughness, you gain 1 life."
static MARKSMAN: CardDef = vellum_card::definition::card(
    "Marksman",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::deals_damage_equal_to_toughness(
                Subject::A(Filter::Whose(&Players::You)),
                &CREATURE,
            ))
            .effect(&gain_life(you(), 1)),
        ])],
);

/// "Choose target opponent. Whenever a creature you control deals combat damage to that player
/// this turn, you gain 1 life."
static LOOKOUT: CardDef = vellum_card::definition::card(
    "Lookout",
    &[Face::EMPTY.types(Types::SORCERY).abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&grant_trigger_about(1, Players::Target(SpecIx::new(0)))),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
                Dealing::Combat,
                DealtTo::Player,
            )
            .whose(Players::ThatPlayer)
            .until(Duration::EndOfTurn),
        )
        .effect(&gain_life(you(), 1)),
    ])],
);

/// "Permanents controlled by a player who was dealt combat damage by three or more creatures this
/// turn get +1/+1 until end of turn."
const RAIDED: Filter = Filter::ControlledByDealtCombatDamageBy {
    sources: &CREATURE,
    at_least: 3,
};
static PLUNDER: CardDef = vellum_card::definition::card(
    "Plunder",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(RAIDED))
            .effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SOLDIER, &MARKSMAN, &LOOKOUT, &PLUNDER]);
const DECK: &Decklist = &[
    (50, "Plains"),
    (5, "Marksman"),
    (5, "Lookout"),
    (1, "Plunder"),
];

struct Game {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Game {
    fn new() -> Self {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
        let s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
        let x = Scratch::<Large>::new();
        Self { t, s, x }
    }

    /// A stack of `count` 2/2 tokens under `owner`'s control.
    fn soldiers(&mut self, owner: Seat, count: u64) -> LargeSlot {
        let slot = LargeSlot::pool()
            .find(|&s| self.s.object(s).zone() == Zone::Nowhere)
            .expect("free pool slot");
        let card: LargeCardIx = self.t.index_named(SOLDIER.name).expect("a token card");
        self.s
            .make_token_stack(&self.t, slot, owner, Copiable::of_card(card), count)
            .unwrap();
        self.s
            .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        slot
    }

    fn marksman(&mut self, owner: Seat) -> LargeSlot {
        let slot = (self.s.library(owner).iter().copied())
            .find(|&slot| self.s.definition_name(&self.t, slot) == MARKSMAN.name)
            .expect("a Marksman in the library");
        self.s
            .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        slot
    }

    /// Deals `amount` from `source` to `to` and says how often an ability triggered.
    fn triggers(
        &mut self,
        source: LargeSlot,
        to: Recipient<Large>,
        amount: u8,
        combat: bool,
    ) -> u64 {
        let before = self.waiting();
        let source = self.s.object_ref(source);
        crate::facade::continuous::layers::refresh(&mut self.s, &self.t, &mut self.x.events)
            .unwrap();
        let mut game = crate::facade::game::Game::new(&mut self.s, &self.t, &mut self.x.events);
        crate::facade::combat::damage::deal(&mut game, source, to, amount.into(), combat).unwrap();
        self.waiting() - before
    }

    fn waiting(&self) -> u64 {
        self.s.triggers().iter().map(|tr| tr.batch.count()).sum()
    }
}

#[test]
fn damage_equal_to_toughness_counts_each_token_dealt_it() {
    let mut g = Game::new();
    let marksman = g.marksman(Seat::P0);
    let theirs = g.soldiers(Seat::P1, 3);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(g.triggers(marksman, to, 2, false), 3);
    assert_eq!(g.triggers(marksman, to, 1, false), 0);
    assert_eq!(g.triggers(marksman, to, 2, true), 0);
}

/// One token of a stack of sources deals its own 2 damage, which is not divided among them.
#[test]
fn damage_equal_to_toughness_is_one_sources_amount() {
    let mut g = Game::new();
    g.marksman(Seat::P0);
    let mine = g.soldiers(Seat::P0, 4);
    let theirs = g.soldiers(Seat::P1, 1);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(g.triggers(mine, to, 2, false), 1);
    assert_eq!(g.triggers(mine, to, 8, false), 0);
}

#[test]
fn an_ability_about_one_player_triggers_for_each_token_that_hits_them() {
    let mut g = Game::new();
    let me = Seat::P0;
    let them = me.other();
    let mine = g.soldiers(me, 5);
    let of = AbilityRef {
        source: None,
        card: g.t.index_named(LOOKOUT.name).expect("a Lookout"),
        face: FaceIx::FRONT,
        ability: TriggeredAbility::own(AbilityIx::new(1)),
        controller: me.into(),
    };
    g.s.delay_trigger_about(of, them).unwrap();
    assert_eq!(g.triggers(mine, Recipient::Player(them), 10, true), 5);
    assert_eq!(g.triggers(mine, Recipient::Player(them), 10, false), 0);
    assert_eq!(g.triggers(mine, Recipient::Player(me), 10, true), 0);
}

/// How many creatures dealt `player` combat damage this turn, and whether their permanent in
/// `slot` is one of a player dealt it by three or more.
fn raided(g: &Game, player: Seat, slot: LargeSlot) -> (u64, bool) {
    use crate::facade::filter::Evaluate as _;
    use vellum_kernel::UnsignedNumber as _;
    let you = player.other();
    let passes = RAIDED.matches(&g.s, &g.t, slot, you, &vellum_card::Words::NONE);
    (
        g.s.combat_damagers(&g.t, &CREATURE, player).to_u64(),
        passes,
    )
}

/// Each token of a stack is a source of its own, and is counted once however often it deals
/// damage: again as one stack, and again after the stack was split between two damage steps.
#[test]
fn each_token_of_a_stack_is_one_source_of_combat_damage() {
    let mut g = Game::new();
    let two = g.soldiers(Seat::P0, 2);
    let theirs = g.soldiers(Seat::P1, 1);
    let to = Recipient::Player(Seat::P1);
    g.triggers(two, to, 4, false);
    assert_eq!(
        raided(&g, Seat::P1, theirs),
        (0, false),
        "not combat damage"
    );
    g.triggers(two, to, 4, true);
    assert_eq!(raided(&g, Seat::P1, theirs), (2, false));
    let split = g.s.split_token_stack(&mut Sink::off(), two, 1).unwrap();
    g.triggers(two, to, 2, true);
    g.triggers(split, to, 2, true);
    assert_eq!(raided(&g, Seat::P1, theirs), (2, false), "the same tokens");
    let third = g.soldiers(Seat::P0, 1);
    g.triggers(third, to, 2, true);
    assert_eq!(raided(&g, Seat::P1, theirs), (3, true));
    assert_eq!(raided(&g, Seat::P0, two), (0, false), "their attacker's");
}
