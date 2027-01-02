//! When a merged (mutated) or melded permanent goes to a graveyard, an effect that finds "that
//! card", "this card", or "the sacrificed card" there finds every card of that permanent that is
//! still in that graveyard (CR 731.3c, CR 713.8c), including cards under a token leader. A card
//! that leaves the graveyard is no longer part of the group.

use vellum_card::definition::{FaceUse, Shape, card_with_shape};
use vellum_card::effect::build::{
    carried_object, create_tokens, creature, delay_with, destroy, exile, meld, onto_battlefield,
    onto_battlefield_under, put_onto_battlefield, sequence, target, this, you, yours,
};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, CastingOption, Cost, CostAction, CostPart, Effect, Face,
    FaceIx, Filter, ManaCost, ObjectAbility, Objects, Players, SizedTokens, Subject, TargetSpec,
    Trigger, TriggerEvent, TurnStep, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A creature with "Mutate {0}", so that the game has merged permanents.
static MUTATING: CardDef = vellum_card::definition::card(
    "Test Mutating",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Mutate(target()))],
        casting: &[CastingOption::mutate(ManaCost::NONE, 0)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Rescue from the Underworld with mana cost {0}: sacrifice a creature, target a creature card in
/// your graveyard, return that card and the sacrificed card at the beginning of your next upkeep.
static RESCUE: CardDef = vellum_card::definition::card(
    "Test Rescue",
    &[Face {
        types: Types::INSTANT,
        additional_cost: &[CostPart::sacrifice(creature())],
        abilities: &[
            Ability::spell()
                .target(&TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    yours(),
                ])))
                .effect(&sequence(&[
                    delay_with(
                        1,
                        Objects::And(&target(), &Objects::Paid(CostAction::Sacrifice)),
                    ),
                    exile(this()),
                ])),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
                &put_onto_battlefield(&onto_battlefield_under(carried_object(), Players::You)),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A creature with "When this creature dies, return this card to the battlefield."
static SELF_RETURNER: CardDef = vellum_card::definition::card(
    "Test Self Returner",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::This) }).effect(
                &put_onto_battlefield(&onto_battlefield(Objects::ThisIn(CardZone::Graveyard))),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A permanent with "Whenever another creature dies, return that card to the battlefield."
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(
            &const { Trigger::of(TriggerEvent::Dies, Subject::Another(creature())) },
        )
        .effect(&put_onto_battlefield(&onto_battlefield(
            Objects::TriggeredOnIn(CardZone::Graveyard),
        )))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Destroy target creature."
static KILL: CardDef = vellum_card::definition::card(
    "Test Kill",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Exile target card from a graveyard."
static EXILE_GY: CardDef = vellum_card::definition::card(
    "Test Exile Graveyard",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&exile(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static LEFT: CardDef = card_with_shape(
    "Test Left Half",
    Shape::Meld {
        with: "Test Right Half",
        into: "Test Whole",
    },
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::NONE).effect(&meld(Filter::Types(Types::CREATURE)))],
        has_mana_cost: true,
        cost: vellum_card::mana("{2}"),
        ..Face::EMPTY
    }],
);

static RIGHT: CardDef = card_with_shape(
    "Test Right Half",
    Shape::Meld {
        with: "Test Left Half",
        into: "Test Whole",
    },
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::NONE).effect(&meld(Filter::Types(Types::CREATURE)))],
        has_mana_cost: true,
        cost: vellum_card::mana("{3}"),
        ..Face::EMPTY
    }],
);

static WHOLE: CardDef = card_with_shape(
    "Test Whole",
    Shape::Melded,
    &[Face {
        types: Types::CREATURE,
        power: Some(6),
        toughness: Some(6),
        use_of_face: FaceUse::Melded,
        ..Face::EMPTY
    }],
);

static TOKEN: CardDef = vellum_card::definition::card(
    "Test Token",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

static TOKEN_MAKER: CardDef = vellum_card::definition::card(
    "Test Token Maker",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&create_tokens(you(), &TOKEN, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
)
.creating(&[&TOKEN]);

static SIZED_OOZE: CardDef = vellum_card::definition::card(
    "Test Sized Ooze",
    &[Face {
        types: Types::CREATURE,
        abilities: &[Ability::sized_by_x()],
        ..Face::EMPTY
    }],
);

/// "Destroy target creature. Create an X/X creature token, where X is the total mana value of
/// permanents destroyed this way."
static DESTROY_AND_MINT: CardDef = vellum_card::definition::card(
    "Test Destroy and Mint",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                Effect::CreateSizedTokens(&SizedTokens {
                    player: you(),
                    token: &SIZED_OOZE,
                    count: Amount::Fixed(1),
                    size: Amount::ManaValueDestroyed,
                }),
            ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
)
.creating(&[&SIZED_OOZE]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &MUTATING,
    &RESCUE,
    &SELF_RETURNER,
    &WATCHER,
    &KILL,
    &EXILE_GY,
    &LEFT,
    &RIGHT,
    &WHOLE,
    &TOKEN_MAKER,
    &DESTROY_AND_MINT,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, BEAR.name),
    (4, MUTATING.name),
    (4, RESCUE.name),
    (4, SELF_RETURNER.name),
    (4, WATCHER.name),
    (4, KILL.name),
    (4, EXILE_GY.name),
    (4, LEFT.name),
    (4, RIGHT.name),
    (4, WHOLE.name),
    (4, TOKEN_MAKER.name),
    (4, DESTROY_AND_MINT.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn merge_onto(g: &mut Game, onto: Slot, card_name: &str, on_top: bool) -> Slot {
    let card = g.give(g.me, card_name, Zone::Hand);
    g.s.board().place(card, Zone::Stack).unwrap();
    let spell = g.s.spell(g.s.object_ref(card)).unwrap();
    let host = g.s.permanent_at(onto).unwrap();
    g.s.merge(&mut Sink::off(), spell, FaceIx::FRONT, host, on_top)
        .unwrap();
    card
}

fn create_token(g: &mut Game) -> Slot {
    let before = g.s.in_zone(Zone::Battlefield);
    let maker = g.give(g.me, TOKEN_MAKER.name, Zone::Hand);
    g.pick(cast(maker));
    g.pass_both();
    (g.s.in_zone(Zone::Battlefield) & !before)
        .sole()
        .expect("one token created")
}

fn settle_to_priority(g: &mut Game) {
    while g.decide().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

fn advance_to_my_next_main(g: &mut Game) {
    let start_turn = g.s.turn().number();
    for _ in 0..200 {
        let d = g.decide();
        if g.s.turn().number() > start_turn
            && g.s.turn().active() == g.me
            && g.s.turn().step() == TurnStep::PrecombatMain
        {
            return;
        }
        assert_ne!(d.len(), 0);
        g.choose(Choice(0));
    }
    panic!(
        "never reached next main phase: turn={} active={:?} step={:?} stack={}",
        g.s.turn().number(),
        g.s.turn().active(),
        g.s.turn().step(),
        g.s.stack().len()
    );
}

fn cast_rescue(g: &mut Game, sacrifice: Slot, target_in_gy: Slot) {
    let rescue = g.give(g.me, RESCUE.name, Zone::Hand);
    g.pick(cast(rescue));
    while g.decide().kind != DecisionKind::Priority {
        let d = g.current();
        if d.kind == DecisionKind::Target {
            g.pick_object(target_in_gy);
        } else if d.prompt.purpose == vellum_card::Purpose::PileOrder {
            g.choose(Choice(0));
        } else {
            g.pick_object(sacrifice);
        }
    }
}

#[test]
fn rescue_returns_every_card_of_a_sacrificed_mutated_creature() {
    let mut g = game();
    let under = g.give(g.me, BEAR.name, Zone::Battlefield);
    let top = merge_onto(&mut g, under, MUTATING.name, true);
    let gy_target = g.give(g.me, BEAR.name, Zone::Graveyard);

    cast_rescue(&mut g, under, gy_target);
    advance_to_my_next_main(&mut g);

    for slot in [gy_target, under, top] {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        assert_eq!(g.s.controller(slot), g.me);
    }
    g.s.check_invariants(&g.t).unwrap();
}

#[test]
fn rescue_returns_both_cards_of_a_sacrificed_melded_creature() {
    let mut g = game();
    let left = g.give(g.me, LEFT.name, Zone::Battlefield);
    let right = g.give(g.me, RIGHT.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: left,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    g.pass_both();
    assert_eq!(g.s.object(right).zone(), Zone::Merged);

    let gy_target = g.give(g.me, BEAR.name, Zone::Graveyard);
    cast_rescue(&mut g, left, gy_target);
    advance_to_my_next_main(&mut g);

    for slot in [gy_target, left, right] {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        assert_eq!(g.s.controller(slot), g.me);
    }
    g.s.check_invariants(&g.t).unwrap();
}

#[test]
fn rescue_returns_cards_under_a_sacrificed_token_leader() {
    let mut g = game();
    let token = create_token(&mut g);
    let first = merge_onto(&mut g, token, MUTATING.name, true);
    let second = merge_onto(&mut g, token, MUTATING.name, false);
    let gy_target = g.give(g.me, BEAR.name, Zone::Graveyard);

    cast_rescue(&mut g, token, gy_target);
    // Token has ceased to exist after state-based actions.
    assert_eq!(g.s.object(token).zone(), Zone::Nowhere);
    advance_to_my_next_main(&mut g);

    for slot in [gy_target, first, second] {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        assert_eq!(g.s.controller(slot), g.me);
    }
    assert_eq!(g.s.object(token).zone(), Zone::Nowhere);
    g.s.check_invariants(&g.t).unwrap();
}

#[test]
fn this_card_in_a_graveyard_finds_every_card_of_a_merged_permanent() {
    for token_leader in [false, true] {
        let mut g = game();
        let (leader, cards) = if token_leader {
            let token = create_token(&mut g);
            let under = merge_onto(&mut g, token, SELF_RETURNER.name, true);
            let extra = merge_onto(&mut g, token, MUTATING.name, false);
            (token, vec![under, extra])
        } else {
            let base = g.give(g.me, SELF_RETURNER.name, Zone::Battlefield);
            let top = merge_onto(&mut g, base, MUTATING.name, true);
            (base, vec![base, top])
        };

        let kill = g.give(g.me, KILL.name, Zone::Hand);
        g.pick(cast(kill));
        if g.current().kind != DecisionKind::Priority {
            g.pick_object(leader);
        }
        // Resolve KILL, answer any graveyard pile-order prompt, then resolve the dies trigger.
        g.pass_both();
        settle_to_priority(&mut g);
        g.pass_both();
        settle_to_priority(&mut g);

        for slot in cards {
            assert_eq!(
                g.s.object(slot).zone(),
                Zone::Battlefield,
                "token_leader={token_leader}"
            );
        }
        if token_leader {
            assert_eq!(g.s.object(leader).zone(), Zone::Nowhere);
        }
        g.s.check_invariants(&g.t).unwrap();
    }
}

#[test]
fn triggered_on_in_a_graveyard_finds_every_card_of_a_merged_permanent() {
    for token_leader in [false, true] {
        let mut g = game();
        let _watcher = g.give(g.me, WATCHER.name, Zone::Battlefield);
        let (leader, cards) = if token_leader {
            let token = create_token(&mut g);
            let under = merge_onto(&mut g, token, MUTATING.name, true);
            (token, vec![under])
        } else {
            let base = g.give(g.me, BEAR.name, Zone::Battlefield);
            let top = merge_onto(&mut g, base, MUTATING.name, true);
            (base, vec![base, top])
        };

        let kill = g.give(g.me, KILL.name, Zone::Hand);
        g.pick(cast(kill));
        if g.current().kind != DecisionKind::Priority {
            g.pick_object(leader);
        }
        g.pass_both();
        settle_to_priority(&mut g);
        g.pass_both();
        settle_to_priority(&mut g);

        for slot in cards {
            assert_eq!(
                g.s.object(slot).zone(),
                Zone::Battlefield,
                "token_leader={token_leader}"
            );
        }
        if token_leader {
            assert_eq!(g.s.object(leader).zone(), Zone::Nowhere);
        }
        g.s.check_invariants(&g.t).unwrap();
    }
}

#[test]
fn a_card_that_leaves_the_graveyard_is_no_longer_found_with_its_pile() {
    for exile_leader in [false, true] {
        let mut g = game();
        let under = g.give(g.me, BEAR.name, Zone::Battlefield);
        let top = merge_onto(&mut g, under, MUTATING.name, true);
        let gy_target = g.give(g.me, BEAR.name, Zone::Graveyard);

        let exile_spell = g.give(g.me, EXILE_GY.name, Zone::Hand);
        cast_rescue(&mut g, under, gy_target);
        // Before Rescue resolves, move one of the sacrificed cards out of the graveyard and back
        // into the graveyard as a new object.
        let moved = if exile_leader { under } else { top };
        let stayed = if exile_leader { top } else { under };
        g.pick(cast(exile_spell));
        if g.current().kind != DecisionKind::Priority {
            g.pick_object(moved);
        }
        g.pass_both();
        assert_eq!(g.s.object(moved).zone(), Zone::Exile);
        g.s.move_object(&mut Sink::off(), moved, Zone::Graveyard, Place::Top)
            .unwrap();

        // Resolve Rescue, then its delayed trigger at next upkeep.
        advance_to_my_next_main(&mut g);

        assert_eq!(g.s.object(gy_target).zone(), Zone::Battlefield);
        assert_eq!(
            g.s.object(stayed).zone(),
            Zone::Battlefield,
            "exile_leader={exile_leader}"
        );
        assert_eq!(
            g.s.object(moved).zone(),
            Zone::Graveyard,
            "exile_leader={exile_leader}"
        );
        g.s.check_invariants(&g.t).unwrap();
    }
}

/// Destroying a melded permanent records the sum of both front faces' mana values in its
/// last-known information (CR 713.5c, CR 608.2h), not the combined back face's 0.
#[test]
fn destroying_a_melded_creature_keeps_the_sum_of_both_front_mana_values() {
    let mut g = game();
    let left = g.give(g.me, LEFT.name, Zone::Battlefield);
    let right = g.give(g.me, RIGHT.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: left,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    g.pass_both();
    assert_eq!(g.s.object(right).zone(), Zone::Merged);
    assert_eq!(g.s.mana_value(&g.t, left), 5);

    let spell = g.give(g.me, DESTROY_AND_MINT.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(left);
    g.pass_both();

    assert_eq!(g.s.object(left).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(right).zone(), Zone::Graveyard);
    let ooze =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.object(slot).is_token())
            .expect("sized token created");
    assert_eq!(g.s.power(&g.t, ooze), 5);
    assert_eq!(g.s.toughness(&g.t, ooze), 5);
    g.s.check_invariants(&g.t).unwrap();
}
