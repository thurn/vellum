//! Tests for the seven cost clauses: random-discard activations, putting a hand card on top of
//! library as a cost, unattaching this Equipment and casting a found card from a library,
//! checking colors of a paid cost object, counting colors of a sacrificed permanent, paying any
//! amount of extra mana for entering counters, and granting replicate equal to mana cost.

use vellum_card::definition::card;
use vellum_card::effect::build::{
    deal_damage_to_any_target, draw, exile, graveyard_of, if_else, if_then, may_cast_free,
    return_to_hand, sacrifice_chosen, search, sequence, shuffle, this, those, you,
};
use vellum_card::prelude::{creature, instant_or_sorcery, mana_value_at_most, sacrificed};
use vellum_card::{
    Ability, Amount, CardDef, CastingOption, Castings, Colors, Condition, Cost, CostAction,
    CostPart, CounterKind, Effect, Face, FaceIx, Filter, Found, LayerSpec, ManaColor, ManaCost,
    ManaSet, Modification, ObjectAbility, Objects, PickLimit, Place, Players, Prompt, Purpose,
    Recipients, RuleChange, SpecIx, Subtype, Subtypes, TargetSpec, Types, mana,
};

use super::cast::{BEAR, Game, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

pub(super) static MOUNTAIN: CardDef = card(
    "Test Mountain",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))],
        has_mana_cost: false,
        ..Face::EMPTY
    }],
);

static PLAINS: CardDef = card(
    "Test Plains",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::White))],
        has_mana_cost: false,
        ..Face::EMPTY
    }],
);

static RANDOM_DISCARDER: CardDef = card(
    "Test Random Discarder",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        cost: mana("{2}{R}{R}"),
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::of(mana("{R}"), &[CostPart::discard_at_random(1)]))
                .target(&TargetSpec::any_target())
                .effect(&if_else(
                    Condition::Is(Objects::Paid(CostAction::Discard), Filter::Multicolored),
                    &deal_damage_to_any_target(4),
                    &deal_damage_to_any_target(2),
                )),
        ],
        ..Face::EMPTY
    }],
);

static GOLD_CREATURE: CardDef = card(
    "Test Gold Creature",
    &[Face {
        types: Types::CREATURE,
        colors: Colors::BLACK.union(Colors::RED),
        power: Some(2),
        toughness: Some(2),
        cost: mana("{B}{R}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TOP_BOUNCER: CardDef = card(
    "Test Top Bouncer",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        cost: mana("{6}"),
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::put_on_top(Filter::Any)],
        ))
        .effect(&return_to_hand(this()))],
        ..Face::EMPTY
    }],
);

static FORGER_EQUIP: CardDef = card(
    "Test Forger Equip",
    &[Face {
        types: Types::ARTIFACT,
        cost: mana("{3}"),
        has_mana_cost: true,
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(4, 0)],
            }),
            Ability::activated(Cost::of(
                mana("{R}{W}"),
                &[CostPart::This(CostAction::Unattach)],
            ))
            .effect(&sequence(&[
                search(
                    you(),
                    Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Colors(Colors::RED),
                            Filter::Colors(Colors::WHITE),
                        ]),
                        Filter::Types(Types::INSTANT),
                        mana_value_at_most(4),
                    ]),
                    Found::KeepWithoutShuffle,
                ),
                may_cast_free(you(), those()),
                shuffle(you()),
            ])),
            Ability::equip(mana("{1}")),
        ],
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Equipment]))],
);

pub(super) static RED_BOLT: CardDef = card(
    "Test Red Bolt",
    &[Face {
        types: Types::INSTANT,
        colors: Colors::RED,
        cost: mana("{R}"),
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3))],
        ..Face::EMPTY
    }],
);

static RED_X_BURN: CardDef = card(
    "Test Red X Burn",
    &[Face {
        types: Types::INSTANT,
        colors: Colors::RED,
        cost: mana("{X}{R}"),
        has_mana_cost: true,
        abilities: &[Ability::spell().target(&TargetSpec::any_target()).effect(
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
        )],
        ..Face::EMPTY
    }],
);

static BLOOD_WITCH: CardDef = card(
    "Test Blood Witch",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(1),
        cost: mana("{1}{B}{R}"),
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::sacrifice(creature())]))
                .target(&TargetSpec::any_target())
                .effect(&sequence(&[
                    if_then(
                        Condition::Is(
                            Objects::Paid(CostAction::Sacrifice),
                            Filter::Colors(Colors::RED),
                        ),
                        &deal_damage_to_any_target(2),
                    ),
                    if_then(
                        Condition::Is(
                            Objects::Paid(CostAction::Sacrifice),
                            Filter::Colors(Colors::BLACK),
                        ),
                        &draw(you(), 1),
                    ),
                ])),
        ],
        ..Face::EMPTY
    }],
);

static SAC_RETURN: CardDef = card(
    "Test Sac Return",
    &[Face {
        types: Types::INSTANT,
        cost: mana("{1}"),
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            sacrifice_chosen(you(), creature(), 1),
            Effect::ChooseCards {
                player: you(),
                among: graveyard_of(&Players::You),
                count: Amount::ColorsOf(sacrificed()),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
            exile(this()),
        ]))],
        ..Face::EMPTY
    }],
);

pub(super) static CHORUS_RULE: CardDef = card(
    "Test Chorus Rule",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(8),
        cost: mana("{4}"),
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange::pay_more_for_counters(
            creature(),
            CounterKind::PlusOne,
        ))],
        ..Face::EMPTY
    }],
);

pub(super) static DJINN_RULE: CardDef = card(
    "Test Djinn Rule",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(5),
        cost: mana("{5}"),
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange::spells_have_replicate(
            instant_or_sorcery(),
        ))],
        ..Face::EMPTY
    }],
);

static PRINTED_REPLICATE: CardDef = card(
    "Test Printed Replicate",
    &[Face {
        types: Types::INSTANT,
        cost: mana("{R}"),
        has_mana_cost: true,
        casting: &[CastingOption::Replicate {
            cost: mana("{R}"),
            parts: &[],
        }],
        abilities: &[
            Ability::replicate(),
            Ability::spell()
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(1)),
        ],
        ..Face::EMPTY
    }],
);

pub(super) static CHEAP_CREATURE: CardDef = card(
    "Test Cheap Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        cost: mana("{1}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &MOUNTAIN,
    &PLAINS,
    &BEAR,
    &CHEAP_CREATURE,
    &RANDOM_DISCARDER,
    &GOLD_CREATURE,
    &TOP_BOUNCER,
    &FORGER_EQUIP,
    &RED_BOLT,
    &RED_X_BURN,
    &BLOOD_WITCH,
    &SAC_RETURN,
    &CHORUS_RULE,
    &DJINN_RULE,
    &PRINTED_REPLICATE,
]);

const DECK: &Decklist = &[
    (12, MOUNTAIN.name),
    (12, PLAINS.name),
    (4, BEAR.name),
    (4, CHEAP_CREATURE.name),
    (4, RANDOM_DISCARDER.name),
    (4, GOLD_CREATURE.name),
    (4, TOP_BOUNCER.name),
    (4, FORGER_EQUIP.name),
    (4, RED_BOLT.name),
    (4, RED_X_BURN.name),
    (4, BLOOD_WITCH.name),
    (4, SAC_RETURN.name),
    (4, CHORUS_RULE.name),
    (4, DJINN_RULE.name),
    (4, PRINTED_REPLICATE.name),
];

fn move_to(game: &mut Game, slot: Slot, zone: Zone) {
    game.s
        .move_object(
            &mut Sink::off(),
            slot,
            zone,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
}

fn clear_hand(game: &mut Game, player: Seat) {
    let cards: Vec<Slot> =
        game.s
            .zone(ZoneKey::Of(player, Zone::Hand))
            .fold(Vec::new(), |mut v, s| {
                v.push(s);
                v
            });
    for slot in cards {
        move_to(game, slot, Zone::Library);
    }
}

pub(super) fn cast_spell(game: &mut Game, slot: Slot) {
    game.pick(Opt::Cast {
        slot,
        costs: Castings::NONE,
        face: FaceIx::FRONT,
    });
}

fn pick_search(game: &mut Game, name: &str) -> Slot {
    let opt = game
        .current()
        .candidates
        .options()
        .find(|o| matches!(o, Opt::Object(slot) if game.s.definition_name(&game.t, *slot) == name))
        .unwrap_or_else(|| panic!("no search option for {name}"));
    let Opt::Object(slot) = opt else {
        unreachable!();
    };
    game.pick(opt);
    slot
}

#[test]
fn random_discard_activation_requires_hand_and_reads_paid_colors() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = game.me;
    clear_hand(&mut game, me);
    let anarch = game.give(game.me, RANDOM_DISCARDER.name, Zone::Battlefield);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    let activate = Opt::Activate {
        slot: anarch,
        ability: ObjectAbility::own(0),
    };
    assert!(index_of(&game.current(), activate).is_none());

    let gold = game.give(game.me, GOLD_CREATURE.name, Zone::Hand);
    assert!(index_of(&game.current(), activate).is_some());
    game.pick(activate);
    game.pick(Opt::Player(game.them));
    assert_eq!(game.s.object(gold).zone(), Zone::Graveyard);
    game.pass_both();
    assert_eq!(game.s.player(game.them).life(), 16);

    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    game.give(game.me, BEAR.name, Zone::Hand);
    game.pick(activate);
    game.pick(Opt::Player(game.them));
    game.pass_both();
    assert_eq!(game.s.player(game.them).life(), 14);
}

#[test]
fn put_on_top_activation_moves_card_and_sets_put_on_top_prompt() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = game.me;
    clear_hand(&mut game, me);
    let bouncer = game.give(game.me, TOP_BOUNCER.name, Zone::Battlefield);
    let activate = Opt::Activate {
        slot: bouncer,
        ability: ObjectAbility::own(0),
    };
    assert!(index_of(&game.current(), activate).is_none());

    let card_a = game.give(game.me, BEAR.name, Zone::Hand);
    let card_b = game.give(game.me, MOUNTAIN.name, Zone::Hand);
    game.pick(activate);
    let d = game.current();
    assert_eq!(d.kind, DecisionKind::ChooseObject);
    assert_eq!(d.prompt.purpose, Purpose::Discard);
    assert_eq!(d.prompt.places, [Place::Top, Place::None]);
    assert!(object_index(&d, card_a).is_some());
    assert!(object_index(&d, card_b).is_some());
    game.pick_object(card_a);
    assert_eq!(game.s.library(game.me).last().copied(), Some(card_a));
    game.pass_both();
    assert_eq!(game.s.object(bouncer).zone(), Zone::Hand);
}

#[test]
fn unattach_this_casts_found_card_from_library_or_declines_and_forces_x_zero() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let bear = game.give(game.me, BEAR.name, Zone::Battlefield);
    let equip = game.give(game.me, FORGER_EQUIP.name, Zone::Battlefield);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    game.give(game.me, PLAINS.name, Zone::Battlefield);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    let unattach_act = Opt::Activate {
        slot: equip,
        ability: ObjectAbility::own(1),
    };
    assert!(index_of(&game.current(), unattach_act).is_none());

    // Equip to bear first.
    game.pick(Opt::Activate {
        slot: equip,
        ability: ObjectAbility::own(2),
    });
    if game.current().kind == DecisionKind::Target {
        game.pick_object(bear);
    }
    game.pass_both();
    assert!(index_of(&game.current(), unattach_act).is_some());

    // Case 1: search for RED_BOLT and cast it free.
    game.pick(unattach_act);
    assert!(game.s.object(equip).attachment().is_none());
    game.pass_both();
    assert_eq!(game.current().prompt.purpose, Purpose::Search);
    pick_search(&mut game, RED_BOLT.name);
    let cast_opt = game
        .current()
        .candidates
        .options()
        .find(|o| !matches!(o, Opt::Pass))
        .expect("cast option for found library card");
    game.pick(cast_opt);
    game.pick(Opt::Player(game.them));
    game.pass_both();
    assert_eq!(game.s.player(game.them).life(), 17);

    // Case 2: re-equip, find RED_X_BURN, cast free -> X must be 0.
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    game.give(game.me, PLAINS.name, Zone::Battlefield);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    game.pick(Opt::Activate {
        slot: equip,
        ability: ObjectAbility::own(2),
    });
    if game.current().kind == DecisionKind::Target {
        game.pick_object(bear);
    }
    game.pass_both();
    game.pick(unattach_act);
    game.pass_both();
    pick_search(&mut game, RED_X_BURN.name);
    let cast_opt = game
        .current()
        .candidates
        .options()
        .find(|o| !matches!(o, Opt::Pass))
        .expect("cast option for X instant");
    game.pick(cast_opt);
    game.pick(Opt::Player(game.them));
    game.pass_both();
    assert_eq!(game.s.player(game.them).life(), 17);

    // Case 3: re-equip, find bolt, decline -> bolt stays in library.
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    game.give(game.me, PLAINS.name, Zone::Battlefield);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    game.pick(Opt::Activate {
        slot: equip,
        ability: ObjectAbility::own(2),
    });
    if game.current().kind == DecisionKind::Target {
        game.pick_object(bear);
    }
    game.pass_both();
    game.pick(unattach_act);
    game.pass_both();
    let bolt2 = pick_search(&mut game, RED_BOLT.name);
    game.pick(Opt::Pass);
    assert_eq!(game.s.object(bolt2).zone(), Zone::Library);
}

#[test]
fn paid_kind_checks_colors_of_sacrificed_creature() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let witch = game.give(game.me, BLOOD_WITCH.name, Zone::Battlefield);
    let gold = game.give(game.me, GOLD_CREATURE.name, Zone::Battlefield);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    let hand_before = game.s.zone(ZoneKey::Of(game.me, Zone::Hand)).count();
    game.pick(Opt::Activate {
        slot: witch,
        ability: ObjectAbility::own(0),
    });
    game.pick(Opt::Player(game.them));
    game.pick_object(gold);
    game.pass_both();
    assert_eq!(game.s.player(game.them).life(), 18);
    assert_eq!(
        game.s.zone(ZoneKey::Of(game.me, Zone::Hand)).count(),
        hand_before + 1
    );
}

#[test]
fn sacrificed_colors_counts_colors_and_can_return_sacrificed_creature() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let gold = game.give(game.me, GOLD_CREATURE.name, Zone::Battlefield);
    let gy_card = game.give(game.me, BEAR.name, Zone::Graveyard);
    let spell = game.give(game.me, SAC_RETURN.name, Zone::Hand);
    game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    cast_spell(&mut game, spell);
    game.pass_both();
    game.pick(Opt::Object(gold));
    game.pick(Opt::Object(gy_card));
    assert_eq!(game.s.object(gold).zone(), Zone::Hand);
    assert_eq!(game.s.object(gy_card).zone(), Zone::Hand);
    assert_eq!(game.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn pay_more_for_counters_adds_counters_and_two_instances_pay_separately() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let chorus1 = game.give(game.me, CHORUS_RULE.name, Zone::Battlefield);
    let _chorus2 = game.give(game.me, CHORUS_RULE.name, Zone::Battlefield);
    for _ in 0..5 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let crit = game.give(game.me, CHEAP_CREATURE.name, Zone::Hand);
    cast_spell(&mut game, crit);
    assert_eq!(game.current().prompt.purpose, Purpose::PayMoreForCounters);
    game.pick(Opt::Number(2));
    assert_eq!(game.current().prompt.purpose, Purpose::PayMoreForCounters);
    game.pick(Opt::Number(1));
    move_to(&mut game, chorus1, Zone::Graveyard);
    game.pass_both();
    assert_eq!(game.s.object(crit).zone(), Zone::Battlefield);
    assert_eq!(game.s.counters(crit).get(CounterKind::PlusOne), 3);
}

#[test]
fn grant_replicate_uses_x_and_triggers_separately_from_printed_replicate() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let djinn = game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    for _ in 0..4 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let x_burn = game.give(game.me, RED_X_BURN.name, Zone::Hand);
    cast_spell(&mut game, x_burn);
    assert_eq!(game.current().kind, DecisionKind::X);
    game.pick(Opt::Number(1));
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    game.pick(Opt::Number(1));
    game.pick(Opt::Player(game.them));
    move_to(&mut game, djinn, Zone::Graveyard);
    game.pass_both();
    if game.current().kind == DecisionKind::Target {
        game.pick(Opt::Player(game.them));
    }
    game.pass_both();
    game.pass_both();
    assert_eq!(game.s.player(game.them).life(), 18);

    // Printed replicate + granted replicate pay and trigger separately.
    let _djinn2 = game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    for _ in 0..3 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let rep = game.give(game.me, PRINTED_REPLICATE.name, Zone::Hand);
    cast_spell(&mut game, rep);
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    game.pick(Opt::Number(1));
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    game.pick(Opt::Number(1));
    game.pick(Opt::Player(game.them));
    while !game.s.stack().is_empty() {
        let d = game.current();
        if d.kind == DecisionKind::Target {
            game.pick(Opt::Player(game.them));
        } else if d.prompt.purpose == Purpose::TriggerOrder {
            game.choose(crate::facade::Choice(0));
        } else {
            game.pass_both();
        }
    }
    assert_eq!(game.s.player(game.them).life(), 15);
}
