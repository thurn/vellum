//! Combat with copy-on-write token stacks in `State<Large>`: O(1) `Opt::AttackAll`, peeling 1
//! attacker or blocker, blocking 1 of 1,000,000 attackers, lifelink and batched combat triggers,
//! attack tax scaling, and trampling over stacked blockers (normal and deathtouch).

use crate::Other as _;
use vellum_card::definition::Shape;
use vellum_card::effect::build::{draw, gain_life, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, DamageMatch, Effect, Face, Filter, Governed,
    Keywords, ManaColor, ManaCost, ManaSet, Players, Recipients, Replacement, RuleChange, Subject,
    Trigger, TriggerEvent, Types, When,
};
use vellum_kernel::event::Sink;
use vellum_kernel::format::Format;
use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId};
use vellum_kernel::query::Copiable;
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::state::{Count, StackItem, Zone};

use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Outcome, Profile,
    Replay, Scratch, State, Step, TurnStep, apply, next,
};

mod all_block;
mod all_but;
mod beheld;
mod blocking_copies;
mod company;
mod followed;
mod may_prevent;
mod next_time;
mod one_counter;
mod owing;
mod redirected;
mod sources;
mod taken;

mod dealt;
mod divided;
mod enlisted;
mod gains;
mod given_up;
mod picked;
mod shared_out;

static LAND: CardDef = CardDef {
    name: "Plains",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP]),
            ManaSet::one(ManaColor::Colorless),
        )],
        ..Face::EMPTY
    }],
    tokens: &[
        &SOLDIER,
        &ELF_TOKEN,
        &sources::MITE,
        &KNIGHT_TOKEN,
        &BLOCKER_3_3,
        &BIG_BLOCKER_4_4,
        &LIFELINK_TRIGGER_TOKEN,
        &dealt::FRAIL,
        &dealt::STURDY,
        &dealt::HUNTER,
        &owing::MERCENARY,
        &redirected::SHIFTER,
    ],
};

static SOLDIER: CardDef = CardDef {
    name: "Soldier Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ELF_TOKEN: CardDef = CardDef {
    name: "Elf Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static KNIGHT_TOKEN: CardDef = CardDef {
    name: "Knight Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BLOCKER_3_3: CardDef = CardDef {
    name: "Guard Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BIG_BLOCKER_4_4: CardDef = CardDef {
    name: "Wall Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TRAMPLER_10: CardDef = CardDef {
    name: "Colossus",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(10),
        toughness: Some(10),
        keywords: Keywords::TRAMPLE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TRAMPLER_5: CardDef = CardDef {
    name: "Beast",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(5),
        toughness: Some(5),
        keywords: Keywords::TRAMPLE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static DEATHTOUCH_TRAMPLER_10: CardDef = CardDef {
    name: "Venom Colossus",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(10),
        toughness: Some(10),
        keywords: Keywords::TRAMPLE.union(Keywords::DEATHTOUCH),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static DEATHTOUCH_2_2: CardDef = CardDef {
    name: "Viper",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::DEATHTOUCH,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LIFELINK_TRIGGER_TOKEN: CardDef = CardDef {
    name: "Lifelink Rogue",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::LIFELINK,
        abilities: &[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ATTACK_AND_BATCH_WATCHER: CardDef = CardDef {
    name: "Battle Watcher",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(
                &Trigger::of(
                    TriggerEvent::PlayerAttacks(vellum_card::Declared::ANY),
                    Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You),
            )
            .effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Carried,
            }),
            Ability::triggered(
                &Trigger::of(
                    TriggerEvent::CombatDamageBatch,
                    Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::EachOpponent),
            )
            .effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Carried,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ATTACK_TAX_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCost(ManaCost::generic(2)),
    when: When::AsUsual,
};

static PRISON: CardDef = CardDef {
    name: "Tax Prison",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&ATTACK_TAX_RULE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static RAID_CHECKER: CardDef = CardDef {
    name: "Raid Checker",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&vellum_card::Condition::AttackedThisTurn(Players::You))
                .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "If a source you control would deal damage to an opponent, prevent that damage and each opponent
/// mills that many cards", "it deals that much damage plus 2 instead" and "Combat damage can't be
/// prevented", all on one permanent, so that no order is asked for.
static MILLER: CardDef = CardDef {
    name: "Mill Field",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::replacing(&Replacement::prevents_damage_to_mill(
                &TO_AN_OPPONENT,
                Players::EachOpponent,
            )),
            Ability::replacing(&vellum_card::phrases::damage_plus(&TO_AN_OPPONENT, 2)),
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::PreventDamage { combat_only: true },
                when: When::Never,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TO_AN_OPPONENT: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    to: Some(Recipients::Players(Players::EachOpponent)),
    combat: None,
};

static TABLE: CardTable = CardTable::new(&[
    &LAND,
    &SOLDIER,
    &ELF_TOKEN,
    &KNIGHT_TOKEN,
    &BLOCKER_3_3,
    &BIG_BLOCKER_4_4,
    &TRAMPLER_10,
    &TRAMPLER_5,
    &DEATHTOUCH_TRAMPLER_10,
    &DEATHTOUCH_2_2,
    &LIFELINK_TRIGGER_TOKEN,
    &ATTACK_AND_BATCH_WATCHER,
    &PRISON,
    &RAID_CHECKER,
    &sources::SOURCE_COUNTER,
    &sources::DEALER_COUNTER,
    &sources::TORCH,
    &MILLER,
    &all_but::WARD,
    &all_but::WARD_GIVER,
    &all_but::WARD_EMBLEM,
    &one_counter::HALO,
    &gains::BONUS,
    &all_block::KRAKEN,
    &owing::PROWLER,
    &owing::CLOISTER,
    &owing::ABBOT,
]);

const DECK: &Decklist = &[
    (32, "Plains"),
    (4, "Colossus"),
    (4, "Beast"),
    (4, "Venom Colossus"),
    (4, "Viper"),
    (4, "Battle Watcher"),
    (4, "Tax Prison"),
    (4, "Raid Checker"),
    (4, "Mill Field"),
    (4, "Single Halo"),
    (4, "Source Counter"),
    (4, "Dealer Counter"),
    (4, "Test Torch"),
    (4, "Gain Bonus"),
    (1, all_but::WARD.name),
    (1, all_but::WARD_GIVER.name),
    (4, "Kraken"),
    (4, "Prowler"),
    (1, owing::CLOISTER.name),
    (1, owing::ABBOT.name),
];

struct LargeGame {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
    attacker: crate::facade::ids::Seat,
}

impl LargeGame {
    fn new(seed: u64) -> Self {
        Self::with(&TABLE, DECK, seed)
    }

    fn with(cards: &'static CardTable, deck: &Decklist, seed: u64) -> Self {
        let t = GameTable::new(Format::CONSTRUCTED, cards, [deck, deck]).unwrap();
        let mut s = State::<Large>::deal(&t, seed, Profile::EXACT).unwrap();
        let mut x = Scratch::<Large>::new();
        loop {
            match next(&mut s, &t, &mut x, &mut Replay) {
                Step::Decide(d)
                    if matches!(
                        d.kind,
                        DecisionKind::PlayOrDraw | DecisionKind::KeepOrMulligan
                    ) =>
                {
                    apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                }
                Step::Decide(_) => break,
                Step::Over(o) => panic!("game ended during setup: {o:?}"),
            }
        }
        let attacker = s.turn().active();
        Self { t, s, x, attacker }
    }

    fn defender(&self) -> crate::facade::ids::Seat {
        self.attacker.other()
    }

    fn put_token_stack(
        &mut self,
        owner: crate::facade::ids::Seat,
        def: &'static CardDef,
        count: u64,
    ) -> LargeSlot {
        let slot = LargeSlot::pool()
            .find(|&s| self.s.object(s).zone() == Zone::Nowhere)
            .expect("free pool slot");
        let card: LargeCardIx = self
            .t
            .index_named(def.name)
            .expect("token card in game table");
        let what = Copiable::of_card(card);
        self.s
            .make_token_stack(&self.t, slot, owner, what, count)
            .unwrap();
        self.s
            .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        let perm = self.s.permanent_at(slot).unwrap();
        self.s.set_summoning_sick(perm, false);
        slot
    }

    fn put_card(&mut self, owner: crate::facade::ids::Seat, name: &str) -> LargeSlot {
        let slot = self
            .s
            .library(owner)
            .iter()
            .copied()
            .chain(self.s.hand_by_definition(owner).iter().copied())
            .find(|&slot| {
                self.s
                    .card_def(&self.t, slot)
                    .is_some_and(|c| c.name == name)
            })
            .expect("card in deck");
        self.s
            .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        let perm = self.s.permanent_at(slot).unwrap();
        self.s.set_summoning_sick(perm, false);
        slot
    }

    fn step(&mut self) -> Step<Large> {
        next(&mut self.s, &self.t, &mut self.x, &mut Replay)
    }

    fn expect(&mut self, kind: DecisionKind) -> Decision<Large> {
        match self.step() {
            Step::Decide(d) => {
                assert_eq!(d.kind, kind, "expected {kind:?}, got {:?}", d.kind);
                d
            }
            Step::Over(o) => panic!("expected {kind:?}, got Over({o:?})"),
        }
    }

    fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
        (0..d.len())
            .filter_map(|i| d.candidates.option(Choice(i as u16)))
            .collect()
    }

    fn pick(&mut self, kind: DecisionKind, opt: Opt<Large>) {
        let d = self.expect(kind);
        let opts = Self::options(&d);
        let idx = opts
            .iter()
            .position(|&o| o == opt)
            .unwrap_or_else(|| panic!("{opt:?} not in {opts:?}"));
        apply(
            &mut self.s,
            &self.t,
            &mut self.x,
            &mut Replay,
            Choice(idx as u16),
        );
    }

    fn pass_to_attackers(&mut self) {
        loop {
            match self.step() {
                Step::Decide(d) if d.kind == DecisionKind::Attacker => break,
                Step::Decide(d) if d.kind == DecisionKind::Priority => {
                    apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
                }
                other => panic!("unexpected step while passing to attackers: {other:?}"),
            }
        }
    }

    fn finish_attackers(&mut self) {
        if let Step::Decide(d) = self.step()
            && d.kind == DecisionKind::Attacker
        {
            let opts = Self::options(&d);
            let idx = opts
                .iter()
                .position(|&o| o == Opt::Done)
                .expect("Opt::Done in Attacker decision");
            apply(
                &mut self.s,
                &self.t,
                &mut self.x,
                &mut Replay,
                Choice(idx as u16),
            );
        }
    }

    fn pass_until_end_of_combat_or_over(&mut self) -> Option<Outcome> {
        loop {
            match self.step() {
                Step::Over(o) => return Some(o),
                Step::Decide(_) if self.s.turn().step() == TurnStep::PostcombatMain => return None,
                Step::Decide(d)
                    if matches!(
                        d.kind,
                        DecisionKind::Priority | DecisionKind::Blocker | DecisionKind::TriggerOrder
                    ) =>
                {
                    apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
                }
                other @ Step::Decide(_) => panic!("unexpected step finishing combat: {other:?}"),
            }
        }
    }
}

#[test]
fn million_token_stack_attacks_all_in_one_pick_and_scales_attackers_declared() {
    let mut g = LargeGame::new(1);
    let a = g.attacker;
    let d_seat = g.defender();
    g.put_card(a, "Raid Checker");
    let stack = g.put_token_stack(a, &SOLDIER, 1_000_000);

    g.pass_to_attackers();
    let dec = g.expect(DecisionKind::Attacker);
    let opts = LargeGame::options(&dec);
    assert!(opts.contains(&Opt::attack(stack)));
    assert!(opts.contains(&Opt::AttackAll(stack)));

    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    assert_eq!(g.s.multiplicity(stack), 1_000_000);
    assert!(g.s.object(stack).is_attacking());
    assert_eq!(
        g.s.counted(
            &g.t,
            Count::AttackersDeclared,
            vellum_card::Span::ThisTurn,
            a
        ),
        1_000_000
    );

    g.finish_attackers();
    let outcome = g.pass_until_end_of_combat_or_over();
    assert_eq!(g.s.player(d_seat).life(), 20 - 1_000_000);
    assert!(outcome.is_some());
}

#[test]
fn attacking_with_single_peels_one_token_from_million_stack() {
    let mut g = LargeGame::new(2);
    let a = g.attacker;
    let d_seat = g.defender();
    g.put_card(a, "Raid Checker");
    let stack = g.put_token_stack(a, &SOLDIER, 1_000_000);

    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(stack));

    assert_eq!(g.s.multiplicity(stack), 999_999);
    assert!(!g.s.object(stack).is_attacking());
    assert_eq!(
        g.s.counted(
            &g.t,
            Count::AttackersDeclared,
            vellum_card::Span::ThisTurn,
            a
        ),
        1
    );

    let peeled =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| slot != stack && g.s.object(slot).is_attacking())
            .expect("peeled attacker");
    assert_eq!(g.s.multiplicity(peeled), 1);

    g.pick(DecisionKind::Attacker, Opt::Done);
    assert!(g.pass_until_end_of_combat_or_over().is_none());
    assert_eq!(g.s.player(d_seat).life(), 19);
    assert!(g.s.object(peeled).is_tapped());
    assert!(!g.s.object(stack).is_tapped());
}

#[test]
fn blocking_one_of_million_attackers_leaves_999999_unblocked_and_peels_defending_stack() {
    let mut g = LargeGame::new(3);
    let a = g.attacker;
    let d_seat = g.defender();
    let attackers = g.put_token_stack(a, &KNIGHT_TOKEN, 1_000_000);
    let defenders = g.put_token_stack(d_seat, &BLOCKER_3_3, 10);

    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(attackers));
    g.finish_attackers();

    // Pass priority into DeclareBlockers.
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Blocker => break,
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            other => panic!("unexpected step waiting for DeclareBlockers: {other:?}"),
        }
    }

    // Blocking with defending stack peels 1 blocker; since there is only 1 attacking stack,
    // the engine auto-applies BlockTarget, peeling 1 blocked attacker and leaving 999,999 unblocked.
    g.pick(DecisionKind::Blocker, Opt::Block(defenders));
    let _ = g.expect(DecisionKind::Blocker);
    assert_eq!(g.s.multiplicity(defenders), 9);
    assert_eq!(g.s.multiplicity(attackers), 999_999);
    assert!(!g.s.object(attackers).is_blocked());

    let blocked_attacker =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| slot != attackers && g.s.object(slot).is_blocked())
            .expect("peeled blocked attacker");
    assert_eq!(g.s.multiplicity(blocked_attacker), 1);

    g.pick(DecisionKind::Blocker, Opt::Done);
    let outcome = g.pass_until_end_of_combat_or_over();
    // 999,999 unblocked 2/2 tokens deal 1,999,998 combat damage.
    assert_eq!(g.s.player(d_seat).life(), 20 - 999_999 * 2);
    assert!(outcome.is_some());
}

#[test]
fn stacked_attacker_scales_lifelink_attack_triggers_and_batched_damage_triggers() {
    let mut g = LargeGame::new(4);
    let a = g.attacker;
    let d_seat = g.defender();
    let watcher = g.put_card(a, "Battle Watcher");
    let stack = g.put_token_stack(a, &LIFELINK_TRIGGER_TOKEN, 1_000_000);
    // Keep defender alive after 2,000,000 damage so we can inspect queued combat-damage triggers.
    g.s.gain_life(d_seat, 4_999_980).unwrap();

    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();

    // Event::Attack fired Battle Watcher's PlayerAttacks trigger with count = 1,000,000.
    // Resolve it and advance through combat damage.
    loop {
        match g.step() {
            Step::Decide(_) if g.s.turn().step() == TurnStep::CombatDamage => break,
            Step::Decide(d)
                if matches!(d.kind, DecisionKind::Priority | DecisionKind::TriggerOrder) =>
            {
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            other => panic!("unexpected step: {other:?}"),
        }
    }

    // Defender took 2,000,000 damage.
    assert_eq!(g.s.player(d_seat).life(), 3_000_000);
    // Attacker started at 20, gained 1,000,000 from PlayerAttacks trigger + 2,000,000 from lifelink.
    assert_eq!(g.s.player(a).life(), 20 + 1_000_000 + 2_000_000);

    // Each token triggers for its own two damage. The watcher triggers once for the total.
    // The player may still be choosing the order in which to put them on the stack.
    let mut triggers = Vec::new();
    for entry in g.s.stack() {
        if let StackItem::Triggered { of, info } = entry.item {
            triggers.push((of.source, entry.batch.count(), info.amount));
        }
    }
    for pending in g.s.triggers() {
        triggers.push((
            pending.of.source,
            pending.batch.count(),
            pending.info.amount,
        ));
    }
    triggers.sort_by_key(|&(_, count, _)| count);
    assert_eq!(
        triggers,
        [
            (Some(g.s.object_ref(watcher)), 1, 2_000_000),
            (Some(g.s.object_ref(stack)), 1_000_000, 2),
        ]
    );
}

#[test]
fn attack_tax_scales_by_stack_multiplicity() {
    // Part 1: 4 mana sources with 1,000,000 tokens under {2} tax -> cannot AttackAll, can peel up to 2.
    let mut g = LargeGame::new(5);
    let a = g.attacker;
    let d_seat = g.defender();
    g.put_card(d_seat, "Tax Prison");
    for _ in 0..4 {
        g.put_card(a, "Plains");
    }
    let stack = g.put_token_stack(a, &SOLDIER, 1_000_000);

    g.pass_to_attackers();
    let dec = g.expect(DecisionKind::Attacker);
    let opts = LargeGame::options(&dec);
    assert!(opts.contains(&Opt::attack(stack)));
    assert!(!opts.contains(&Opt::AttackAll(stack)));

    g.pick(DecisionKind::Attacker, Opt::attack(stack));
    g.pick(DecisionKind::Attacker, Opt::attack(stack));
    // After peeling 2 attackers, no more can be paid for so the engine finishes attackers and pays {4}.
    assert!(g.pass_until_end_of_combat_or_over().is_none());
    assert_eq!(g.s.player(d_seat).life(), 18);

    // Part 2: 2,000,000 floating mana with 1,000,000 tokens under {2} tax -> AttackAll offered and pays 2,000,000.
    let mut g = LargeGame::new(6);
    let a = g.attacker;
    let d_seat = g.defender();
    g.put_card(d_seat, "Tax Prison");
    // Two lands ensure DeclareAttackers pauses so we can add the 2,000,000 floating mana in that step.
    for _ in 0..2 {
        g.put_card(a, "Plains");
    }
    let stack = g.put_token_stack(a, &SOLDIER, 1_000_000);

    g.pass_to_attackers();
    g.s.add_mana(a, None, ManaColor::Colorless, 2_000_000)
        .unwrap();
    let dec = g.expect(DecisionKind::Attacker);
    assert!(LargeGame::options(&dec).contains(&Opt::AttackAll(stack)));

    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    let outcome = g.pass_until_end_of_combat_or_over();
    assert_eq!(g.s.player(a).mana()[ManaColor::Colorless], 0);
    assert_eq!(g.s.player(d_seat).life(), 20 - 1_000_000);
    assert!(outcome.is_some());
}

#[test]
fn a_token_of_a_mana_stack_attacks_only_if_the_others_can_pay() {
    // Under {2} per attacker, one of two mana tokens would leave only the other's {1}.
    for (tokens, offered) in [(2, false), (3, true)] {
        let mut g = LargeGame::new(7);
        let a = g.attacker;
        let d_seat = g.defender();
        g.put_card(d_seat, "Tax Prison");
        let elves = g.put_token_stack(a, &ELF_TOKEN, tokens);
        // Its cost is payable by the Elves, so there is a decision either way.
        let soldier = g.put_token_stack(a, &SOLDIER, 1);

        g.pass_to_attackers();
        let dec = g.expect(DecisionKind::Attacker);
        let opts = LargeGame::options(&dec);
        assert!(opts.contains(&Opt::attack(soldier)));
        assert_eq!(opts.contains(&Opt::attack(elves)), offered);
        if offered {
            g.pick(DecisionKind::Attacker, Opt::attack(elves));
            g.finish_attackers();
            assert!(g.pass_until_end_of_combat_or_over().is_none());
            assert_eq!(g.s.player(d_seat).life(), 19);
        }
    }
}

#[test]
fn trampler_and_deathtouch_scale_lethal_and_kill_exact_count_of_stacked_blockers() {
    // Helper: set up attacker + stacked blocker already declared blocking in DeclareBlockers.
    fn run_blocked_combat(
        seed: u64,
        attacker_name: &str,
        blocker_def: &'static CardDef,
        blocker_count: u64,
    ) -> (LargeGame, LargeSlot, LargeSlot) {
        let mut g = LargeGame::new(seed);
        let a = g.attacker;
        let d_seat = g.defender();
        let atk = g.put_card(a, attacker_name);
        let blk = g.put_token_stack(d_seat, blocker_def, blocker_count);

        g.pass_to_attackers();
        g.pick(DecisionKind::Attacker, Opt::attack(atk));
        g.finish_attackers();

        // Advance to DeclareBlockers, then directly declare the entire stack blocking
        // (tests stacked blocker combat damage & trample math directly).
        loop {
            match g.step() {
                Step::Decide(d) if d.kind == DecisionKind::Blocker => break,
                Step::Decide(d) if d.kind == DecisionKind::Priority => {
                    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
                }
                other => panic!("unexpected step waiting for DeclareBlockers: {other:?}"),
            }
        }
        let blk_perm = g.s.permanent_at(blk).unwrap();
        let atk_perm = g.s.permanent_at(atk).unwrap();
        g.s.declare_blocker(blk_perm);
        g.s.block(blk_perm, atk_perm).unwrap();
        assert!(g.pass_until_end_of_combat_or_over().is_none());
        (g, atk, blk)
    }

    // 1. 10/10 trampler vs 3x 2/2 stacked blockers: 6 lethal kills all 3, 4 tramples over, 6 back.
    let (g, atk, blk) = run_blocked_combat(10, "Colossus", &KNIGHT_TOKEN, 3);
    assert_eq!(g.s.player(g.defender()).life(), 16);
    assert_eq!(g.s.object(blk).zone(), Zone::Nowhere);
    assert_eq!(g.s.object(atk).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(atk).damage(), 6);

    // 2. 5/5 trampler vs 3x 2/2 stacked blockers: lethal is 6 > 5 -> 0 trample, 2 killed, 1 survives
    // undamaged, and all 3 blockers deal 6 simultaneous damage back killing the 5/5.
    let (g, atk, blk) = run_blocked_combat(11, "Beast", &KNIGHT_TOKEN, 3);
    assert_eq!(g.s.player(g.defender()).life(), 20);
    assert_eq!(g.s.object(blk).zone(), Zone::Battlefield);
    assert_eq!(g.s.multiplicity(blk), 1);
    assert_eq!(g.s.object(blk).damage(), 0);
    assert_eq!(g.s.object(atk).zone(), Zone::Graveyard);

    // 3. 10/10 trample+deathtouch vs 3x 2/2 stacked blockers: lethal is 3*1=3, 7 tramples over.
    let (g, atk, blk) = run_blocked_combat(12, "Venom Colossus", &KNIGHT_TOKEN, 3);
    assert_eq!(g.s.player(g.defender()).life(), 13);
    assert_eq!(g.s.object(blk).zone(), Zone::Nowhere);
    assert_eq!(g.s.object(atk).damage(), 6);

    // 4. 2/2 deathtouch (no trample) vs 5x 4/4 stacked blockers: kills 2, leaves 3 undamaged.
    let (g, atk, blk) = run_blocked_combat(13, "Viper", &BIG_BLOCKER_4_4, 5);
    assert_eq!(g.s.player(g.defender()).life(), 20);
    assert_eq!(g.s.object(blk).zone(), Zone::Battlefield);
    assert_eq!(g.s.multiplicity(blk), 3);
    assert_eq!(g.s.object(blk).damage(), 0);
    assert_eq!(g.s.object(atk).zone(), Zone::Graveyard);
}

/// Each of five 1/1 tokens is a source of its own: each deals 1 damage plus 2, and the cards
/// milled for the damage of all five are one total.
#[test]
fn damage_milled_for_and_added_to_counts_each_token_of_a_stack() {
    let mut g = LargeGame::new(8);
    let (a, d) = (g.attacker, g.defender());
    g.put_card(a, "Mill Field");
    let stack = g.put_token_stack(a, &SOLDIER, 5);
    let library = g.s.library(d).len();

    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert!(g.pass_until_end_of_combat_or_over().is_none());
    assert_eq!(g.s.player(d).life(), 20 - 15);
    assert_eq!(g.s.library(d).len(), library - 5);
}
