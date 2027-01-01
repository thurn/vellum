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
    tokens: &[&SOLDIER, &COMRADE],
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

/// "Whenever a creature you control deals damage to a creature, you gain 1 life."
static CHRONICLER: CardDef = vellum_card::definition::card(
    "Chronicler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
            Dealing::Any,
            DealtTo::Permanent(&CREATURE),
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "Whenever another creature you control deals damage to a creature, you gain 1 life."
static COMRADE: CardDef = vellum_card::definition::card(
    "Comrade Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::triggered(&Trigger::deals_damage(
            Subject::Another(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
            Dealing::Any,
            DealtTo::Permanent(&CREATURE),
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "You gain life equal to the damage this enchantment has dealt this turn."
static LEDGER: CardDef = vellum_card::definition::card(
    "Ledger",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(vellum_card::Cost::NONE).effect(
            &vellum_card::Effect::GainLife {
                player: you(),
                amount: vellum_card::Amount::DamageBySourceThisTurn(vellum_card::Objects::This),
            },
        )])],
);

/// "Whenever a source deals damage to this creature, you gain that much life."
static MIRROR: CardDef = vellum_card::definition::card(
    "Mirror Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 20)
        .abilities(
            &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
                Subject::This,
                false,
            ))
            .effect(&gain_life(you(), 1))],
        )],
);

static CARDS: CardTable = CardTable::new(&[
    &MIRROR,
    &LAND,
    &SOLDIER,
    &COMRADE,
    &MARKSMAN,
    &LOOKOUT,
    &CHRONICLER,
    &PLUNDER,
    &LEDGER,
]);
const DECK: &Decklist = &[
    (45, "Plains"),
    (5, "Marksman"),
    (5, "Lookout"),
    (5, "Chronicler"),
    (1, "Plunder"),
    (1, "Ledger"),
    (1, "Mirror Token"),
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
        self.tokens(SOLDIER.name, owner, count)
    }

    /// A stack of `count` of the tokens of this name under `owner`'s control.
    fn tokens(&mut self, name: &str, owner: Seat, count: u64) -> LargeSlot {
        let slot = LargeSlot::pool()
            .find(|&s| self.s.object(s).zone() == Zone::Nowhere)
            .expect("free pool slot");
        let card: LargeCardIx = self.t.index_named(name).expect("a token card");
        self.s
            .make_token_stack(&self.t, slot, owner, Copiable::of_card(card), count)
            .unwrap();
        self.s
            .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        slot
    }

    fn marksman(&mut self, owner: Seat) -> LargeSlot {
        self.enchantment(owner, MARKSMAN.name)
    }

    /// The enchantment of this name, moved from `owner`'s library to the battlefield.
    fn enchantment(&mut self, owner: Seat, name: &str) -> LargeSlot {
        let slot = (self.s.library(owner).iter().copied())
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("the enchantment in the library");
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

/// Each token of a stack is dealt noncombat damage of its own, and all of it is what the source dealt.
#[test]
fn each_token_of_a_stack_is_dealt_it() {
    use vellum_kernel::UnsignedNumber as _;
    let mut g = Game::new();
    let ledger = g.enchantment(Seat::P0, LEDGER.name);
    let theirs = g.tokens(SOLDIER.name, Seat::P1, 10);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    g.triggers(ledger, to, 1, false);
    let source = g.s.object_ref(ledger);
    assert_eq!(g.s.damage_dealt_by(source).to_u64(), 10);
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

/// In combat each token of a stack is a source, and stacks that fight each other fight one to one.
/// Noncombat damage is one source's, once for each token dealt it.
#[test]
fn damage_to_a_permanent_counts_each_source_and_each_token_dealt_it() {
    let mut g = Game::new();
    g.enchantment(Seat::P0, CHRONICLER.name);
    let mine = g.soldiers(Seat::P0, 3);
    let one = g.soldiers(Seat::P1, 1);
    let many = g.soldiers(Seat::P1, 4);
    let one = Recipient::Permanent(g.s.object_ref(one));
    let many = Recipient::Permanent(g.s.object_ref(many));
    assert_eq!(g.triggers(mine, one, 1, false), 1);
    assert_eq!(g.triggers(mine, many, 1, false), 4);
    assert_eq!(g.triggers(mine, one, 0, true), 0);
    assert_eq!(g.triggers(mine, one, 3, true), 3);
}

/// Each of three tokens hears the other two deal combat damage, and one of them deal noncombat
/// damage unless it is that one.
#[test]
fn another_creature_that_deals_damage_is_not_the_token_itself() {
    let mut g = Game::new();
    let mine = g.tokens(COMRADE.name, Seat::P0, 3);
    let theirs = g.soldiers(Seat::P1, 1);
    let to = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(g.triggers(mine, to, 3, true), 6);
    assert_eq!(g.triggers(mine, to, 1, false), 2);
}

/// Each trigger carries the damage of its own token.
#[test]
fn each_token_of_a_stack_dealing_combat_damage_triggers_with_its_own_amount() {
    let mut g = Game::new();
    let mine = g.soldiers(Seat::P0, 3);
    let mirror = g.tokens(MIRROR.name, Seat::P1, 1);
    let mirror = Recipient::Permanent(g.s.object_ref(mirror));
    assert_eq!(g.triggers(mine, mirror, 3, true), 3);
    let amounts: Vec<u64> = (g.s.triggers().iter())
        .flat_map(|trigger| {
            let amount = trigger.info.amount;
            std::iter::repeat_n(amount, trigger.batch.count() as usize)
        })
        .collect();
    assert_eq!(amounts, [1; 3]);
}
