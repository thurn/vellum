//! "A spell that targets [something]" ([`Filter::Targets`]): a cast trigger's subject that
//! reads the spell's chosen targets as the spell becomes cast. CR 115.9b reads each target's
//! current state, and CR 115.9c counts the different objects and players chosen for "targets
//! only". Only a spell a player casts triggers it: not an opponent's spell for "you cast", not
//! an ability, and not a copy, which is not cast (see CR 707.10).

use vellum_card::effect::build::{gain_life, modify, sequence, target, you};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Cost, Duration, Effect, Face, Filter, Malformed,
    Modification, ObjectAbility, Objects, Players, Recipients, SpecIx, Subtype, Subtypes,
    TargetKind, TargetSpec, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// "+1/+1 until end of turn" for the `n`th target.
const fn pump(n: u8) -> Effect {
    modify(
        Objects::Target(SpecIx::new(n)),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    )
}

/// A 1/1: "Whenever you cast a spell that targets this creature, you gain 1 life."
static HEROIC: CardDef = card(
    "Test Heroic",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            vellum_card::prelude::targets_this(),
        ))
        .effect(&gain_life(you(), 1))]),
);

/// "Whenever you cast a spell that targets only a single creature you control, you gain 10
/// life." (Leyline of Resonance's subject.)
static LONE: CardDef = card(
    "Test Lone Target",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: vellum_card::prelude::creature_you_control(),
                }),
                only: true,
            },
        ))
        .effect(&gain_life(you(), 10))]),
);

/// A 2/2 with no abilities.
static BEAR: CardDef = card(
    "Test Bear",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2),
);

/// "Target creature gets +1/+1 until end of turn."
static PUMP: CardDef = card(
    "Test Pump",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&pump(0))]),
);

/// "Target creature gets +1/+1 until end of turn. Target creature gets +1/+1 until end of
/// turn." Two instances of "target", which may choose the same creature (see CR 115.3).
static TWIN: CardDef = card(
    "Test Twin Pump",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&sequence(&[pump(0), pump(1)]))]),
);

/// An Aura with "Enchant creature".
static AURA: CardDef = card(
    "Test Aura",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::spell().targeting(&[TargetSpec::creature()])]),
);

/// "{T}: Target creature gets +1/+1 until end of turn."
static TAPPER: CardDef = card(
    "Test Tapper",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&pump(0))]),
);

/// "Copy target spell."
static COPY: CardDef = card(
    "Test Copy",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::CopySpell {
                spells: Objects::Target(SpecIx::new(0)),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &HEROIC, &LONE, &BEAR, &PUMP, &TWIN, &AURA, &TAPPER, &COPY,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Heroic"),
    (1, "Test Lone Target"),
    (2, "Test Bear"),
    (2, "Test Pump"),
    (2, "Test Twin Pump"),
    (1, "Test Aura"),
    (1, "Test Tapper"),
    (1, "Test Copy"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// Both players pass until the stack is empty, putting triggers on it in the first order.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() || g.current().kind == DecisionKind::TriggerOrder {
        if g.current().kind == DecisionKind::TriggerOrder {
            g.choose(crate::facade::Choice(0));
        } else {
            g.pass_both();
        }
    }
}

/// `player` casts `spell`, choosing `targets` in order where the game asks.
fn cast_at(g: &mut Game, spell: Slot, targets: &[Slot]) {
    g.pick(cast(spell));
    for &slot in targets {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(slot);
        }
    }
}

/// My heroic creature, a Bear of mine, and the life I start with.
fn board(g: &mut Game) -> (Slot, Slot, i64) {
    let heroic = g.give(g.me, HEROIC.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    (heroic, bear, life(g, g.me))
}

#[test]
fn my_spell_that_targets_it_triggers_and_one_that_targets_another_does_not() {
    for on_it in [true, false] {
        let mut g = game();
        let (heroic, bear, start) = board(&mut g);
        let pump = g.give(g.me, PUMP.name, Zone::Hand);
        cast_at(&mut g, pump, &[if on_it { heroic } else { bear }]);
        assert_eq!(g.s.stack().len(), 1 + usize::from(on_it), "on it: {on_it}");
        settle(&mut g);
        assert_eq!(life(&g, g.me), start + i64::from(on_it), "on it: {on_it}");
    }
}

#[test]
fn an_opponents_spell_that_targets_it_does_not_trigger_a_you_cast_trigger() {
    let mut g = game();
    let (heroic, _, start) = board(&mut g);
    let them = g.them;
    g.main(them);
    let pump = g.give(them, PUMP.name, Zone::Hand);
    cast_at(&mut g, pump, &[heroic]);
    assert_eq!(g.s.stack().len(), 1, "no trigger");
    settle(&mut g);
    assert_eq!(life(&g, g.me), start);
}

#[test]
fn a_spell_with_two_targets_one_of_them_this_creature_triggers_once() {
    let mut g = game();
    let (heroic, bear, start) = board(&mut g);
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    cast_at(&mut g, twin, &[bear, heroic]);
    settle(&mut g);
    assert_eq!(life(&g, g.me), start + 1);
}

/// CR 115.9c: "If that number is one (even if the spell or ability targets that object or
/// player multiple times)". Two different creatures are two; one creature chosen twice is
/// one.
#[test]
fn targets_only_counts_the_different_objects_chosen() {
    for same in [false, true] {
        let mut g = game();
        let (heroic, bear, start) = board(&mut g);
        g.give(g.me, LONE.name, Zone::Battlefield);
        let twin = g.give(g.me, TWIN.name, Zone::Hand);
        cast_at(&mut g, twin, &[heroic, if same { heroic } else { bear }]);
        settle(&mut g);
        let lone = if same { 10 } else { 0 };
        assert_eq!(
            life(&g, g.me),
            start + 1 + lone,
            "the same creature: {same}"
        );
        if same {
            assert_eq!(g.s.power(&g.t, heroic), 3, "both pumps on it");
        }
    }
}

/// An Aura spell targets the creature it will enchant (see CR 303.4a), as it is cast.
#[test]
fn an_aura_spell_targets_as_it_is_cast_and_triggers() {
    let mut g = game();
    let (heroic, _, start) = board(&mut g);
    let aura = g.give(g.me, AURA.name, Zone::Hand);
    cast_at(&mut g, aura, &[heroic]);
    assert_eq!(g.s.stack().len(), 2, "the Aura and the trigger");
    settle(&mut g);
    assert_eq!(life(&g, g.me), start + 1);
    assert_eq!(g.s.object(aura).zone(), Zone::Battlefield);
}

#[test]
fn an_ability_that_targets_it_is_no_spell_cast() {
    let mut g = game();
    let (heroic, _, start) = board(&mut g);
    let tapper = g.give(g.me, TAPPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: tapper,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(heroic);
    }
    assert_eq!(g.s.stack().len(), 1, "no trigger");
    settle(&mut g);
    assert_eq!(life(&g, g.me), start);
    assert_eq!(g.s.power(&g.t, heroic), 2);
}

/// A copy of a spell is not cast (see CR 707.10), so the copy of a spell that targets the
/// creature does not trigger, though the spell it copies did.
#[test]
fn a_copy_of_a_spell_that_targets_it_does_not_trigger() {
    let mut g = game();
    let (heroic, bear, start) = board(&mut g);
    let pump = g.give(g.me, PUMP.name, Zone::Hand);
    cast_at(&mut g, pump, &[heroic]);
    // The heroic trigger resolves, leaving the spell to copy.
    g.pass_both();
    assert_eq!(life(&g, g.me), start + 1);
    let copy = g.give(g.me, COPY.name, Zone::Hand);
    // The spell is the copy spell's one legal target.
    cast_at(&mut g, copy, &[]);
    settle(&mut g);
    assert_eq!(life(&g, g.me), start + 1, "the copy triggered nothing");
    assert_eq!(g.s.power(&g.t, heroic), 3, "the spell and its copy");
    assert_eq!(g.s.power(&g.t, bear), 2);
}

/// A definition with one face, which [`card`] would check as it compiles.
const fn unchecked(name: &'static str, face: &'static Face) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
}

/// The definition check refuses a "spell that targets" filter where nothing passes it the
/// source: in an effect, and as the subject of a trigger other than a cast trigger.
#[test]
fn the_check_refuses_targets_outside_a_spell_being_cast() {
    static IN_AN_EFFECT: CardDef = unchecked(
        "Test Bad Effect",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::INSTANT)
            .abilities(
                &[
                    Ability::spell().effect(&vellum_card::effect::build::exile(Objects::All {
                        zone: Zone::Stack,
                        filter: vellum_card::prelude::targets_this(),
                    })),
                ],
            ),
    );
    static ENTERS: CardDef = unchecked(
        "Test Bad Trigger",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::leaves_graveyard(
                Players::You,
                vellum_card::prelude::targets_this(),
            ))
            .effect(&gain_life(you(), 1))]),
    );
    static TARGETED_PLAYER: CardDef = unchecked(
        "Test Bad What",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Targets {
                    what: &Recipients::Players(Players::DefendingPlayer),
                    only: false,
                },
            ))
            .effect(&gain_life(you(), 1))]),
    );
    static MIXED_WITH_CHOSEN: CardDef = unchecked(
        "Test Bad Chosen Target",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::All(&[
                    vellum_card::prelude::targets_this(),
                    Filter::Chosen(vellum_card::ChosenKind::Color),
                ]),
            ))
            .effect(&gain_life(you(), 1))]),
    );
    static MIXED_WITH_STAT_AMOUNT: CardDef = unchecked(
        "Test Bad Amount Target",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::All(&[
                    vellum_card::prelude::targets_this(),
                    Filter::Stat {
                        stat: vellum_card::Stat::ManaValue,
                        cmp: vellum_card::Comparison::Equal,
                        value: vellum_card::StatValue::Amount(&vellum_card::Amount::Fixed(1)),
                    },
                ]),
            ))
            .effect(&gain_life(you(), 1))]),
    );
    static INNER_CHOSEN: CardDef = unchecked(
        "Test Bad Inner Chosen",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Chosen(vellum_card::ChosenKind::Color),
                    }),
                    only: false,
                },
            ))
            .effect(&gain_life(you(), 1))]),
    );
    assert_eq!(IN_AN_EFFECT.check(), Err(Malformed::SpellTargets));
    assert_eq!(ENTERS.check(), Err(Malformed::SpellTargets));
    assert_eq!(TARGETED_PLAYER.check(), Err(Malformed::SpellTargets));
    assert_eq!(MIXED_WITH_CHOSEN.check(), Err(Malformed::ChosenValues));
    assert_eq!(
        MIXED_WITH_STAT_AMOUNT.check(),
        Err(Malformed::TwoStatValues)
    );
    assert_eq!(INNER_CHOSEN.check(), Err(Malformed::SpellTargets));
    assert_eq!(HEROIC.check(), Ok(()));
    assert_eq!(LONE.check(), Ok(()));
}

/// The definition check accepts `Players::EachPlayer` in a `Filter::Targets` trigger subject.
#[test]
fn the_check_accepts_each_player_as_target() {
    static ANY_PLAYER: CardDef = unchecked(
        "Test Any Player Target",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Targets {
                    what: &Recipients::Players(Players::EachPlayer),
                    only: false,
                },
            ))
            .effect(&gain_life(you(), 1))]),
    );
    assert_eq!(ANY_PLAYER.check(), Ok(()));
}

/// CR 115.9b: a player target who has left the game is ignored when checking whether a spell
/// targets an opponent.
#[test]
fn a_targeted_player_who_left_the_game_is_ignored() {
    let decks = [DECK, DECK, DECK];
    let sideboards: [&[(u8, &str)]; 3] = [&[], &[], &[]];
    let t = crate::facade::GameTable::for_seats(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        &decks,
        &sideboards,
    )
    .unwrap();
    let mut s =
        crate::facade::State::<vellum_kernel::layout::Large>::deal(&t, 1, Profile::EXACT).unwrap();
    let me = s.turn().starting_player();
    let opp = s.opponents_of(me).in_seat_order().next().unwrap();
    let target = crate::facade::state::Target::player(vellum_card::SpecIx::new(0), opp);
    let what = Recipients::Players(Players::EachOpponent);
    assert!(vellum_kernel::filter::targets_match(
        &s,
        &t,
        &[target],
        &what,
        false,
        me,
        &vellum_card::Words::NONE,
        0,
    ));
    let mut x = crate::facade::scratch::Scratch::recording();
    crate::facade::concede(&mut s, &t, &mut x, opp);
    assert!(!s.players().contains(opp));
    assert!(!vellum_kernel::filter::targets_match(
        &s,
        &t,
        &[target],
        &what,
        false,
        me,
        &vellum_card::Words::NONE,
        0,
    ));
}

/// "Spells your opponents cast that target this creature cost {2} more to cast." (Icefall
/// Regent's.)
static TAX: vellum_card::RuleChange = vellum_card::RuleChange::spell_costs(
    Players::EachOpponent,
    vellum_card::prelude::targets_this(),
    vellum_card::SpellCost::More(2),
);

/// A 2/2 with the tax on spells that target it.
static REGENT: CardDef = card(
    "Test Regent",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::rule_change(&TAX)]),
);

/// {2}: "Destroy target creature."
static KILL: CardDef = card(
    "Test Kill",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::new(2, [0; 6]))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&vellum_card::effect::build::destroy(target()))]),
);

static TAX_CARDS: CardTable = CardTable::new(&[&LAND, &REGENT, &BEAR, &KILL]);

const TAX_DECK: &Decklist = &[
    (20, "Test Land"),
    (1, "Test Regent"),
    (2, "Test Bear"),
    (2, "Test Kill"),
];

/// The opponent's Regent and Bear, and `lands` lands of mine, with Kill in my hand.
fn taxed(lands: usize) -> (Game, Slot, Slot, Slot) {
    let mut g = Game::with(&TAX_CARDS, TAX_DECK, Profile::EXACT);
    let regent = g.give(g.them, REGENT.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let kill = g.give(g.me, KILL.name, Zone::Hand);
    (g, regent, bear, kill)
}

/// The total cost is determined after the targets are chosen (see CR 601.2f), so a spell
/// that would target the creature costs {2} more. With two lands, Kill may target only the
/// Bear; with four, it may target the Regent too and pays for the tax.
#[test]
fn a_spell_that_targets_a_taxing_creature_costs_more() {
    let (mut g, regent, bear, kill) = taxed(2);
    assert!(g.offers_cast(kill), "the Bear is a target it can pay for");
    g.pick(cast(kill));
    let d = g.current();
    assert!(
        d.kind != DecisionKind::Target || crate::cast::object_index(&d, regent).is_none(),
        "the Regent is not offered: {d:?}"
    );
    if d.kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    settle(&mut g);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(regent).zone(), Zone::Battlefield);

    let (mut g, regent, _, kill) = taxed(4);
    g.pick(cast(kill));
    g.pick_object(regent);
    settle(&mut g);
    assert_eq!(g.s.object(regent).zone(), Zone::Graveyard);
    let lands =
        g.s.permanents_with_derived()
            .filter(|&(slot, _)| g.s.object(slot).is_tapped())
            .count();
    assert_eq!(lands, 4, "all four lands paid");
}

/// With the Regent the only creature and too little mana for the tax, Kill is not offered.
#[test]
fn a_spell_with_no_target_it_can_pay_for_is_not_offered() {
    let mut g = Game::with(&TAX_CARDS, TAX_DECK, Profile::EXACT);
    g.give(g.them, REGENT.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let kill = g.give(g.me, KILL.name, Zone::Hand);
    assert!(!g.offers_cast(kill));
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(g.offers_cast(kill));
}
