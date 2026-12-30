//! Reductions that one thing of a turn uses up, with test-only cards: "The first activated ability
//! of an artifact you activate each turn costs {2} less to activate." and "The next spell you cast
//! this turn costs {1} less to cast."

use vellum_card::definition::card;
use vellum_card::effect::build::{change_rule, gain_life, sequence, you};
use vellum_card::{
    Ability, AbilityCost, Amount, CardDef, Comparison, Condition, Cost, CostPart, CostedAbilities,
    Duration, Effect, Face, Filter, KeywordEffect, ManaColor, ManaSet, NextSpellEffect,
    ObjectAbility, Objects, Players, RuleChange, SpellCost, Subtype, SubtypeWords, Subtypes, Term,
    Types, mana,
};

use super::cast::{Game, ISLAND, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};

const PERMANENT: Face = Face {
    cost: mana("{9}"),
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};

static BOSS: CardDef = card(
    "Costs Boss",
    &[Face {
        abilities: &[Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilityCost::OF_ARTIFACTS,
                mana_abilities: true,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::FirstEachTurn,
                targeting: None,
            },
        ))],
        ..PERMANENT
    }],
);
/// An artifact with "{3}: You gain 1 life. {X}: You gain X life. {0}: You gain 1 life."
static ENGINE: CardDef = card(
    "Costs Engine",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::mana(mana("{3}"))).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(mana("{X}"))).effect(&Effect::GainLife {
                player: you(),
                amount: Amount::X,
            }),
            Ability::activated(Cost::mana(mana("{0}"))).effect(&gain_life(you(), 1)),
        ],
        ..PERMANENT
    }],
);
/// An enchantment with "{3}: You gain 1 life."
static SHRINE: CardDef = card(
    "Costs Shrine",
    &[Face {
        abilities: &[Ability::activated(Cost::mana(mana("{3}"))).effect(&gain_life(you(), 1))],
        ..PERMANENT
    }],
);
/// An artifact with "{T}: Add {U}."
static MOX: CardDef = card(
    "Costs Mox",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::part(&CostPart::TAP),
            ManaSet::one(ManaColor::Blue),
        )],
        ..PERMANENT
    }],
);
/// "The next spell you cast this turn costs {1} less to cast." for {0}.
static DISCOUNT: CardDef = card(
    "Costs Discount",
    &[Face {
        cost: mana("{0}"),
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCostsLess(Players::You, 1),
            ))),
        ],
        ..PERMANENT
    }],
);
/// "You gain 1 life." for {2}, an instant.
static BALM: CardDef = card(
    "Costs Balm",
    &[Face {
        cost: mana("{2}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..PERMANENT
    }],
);

/// "The next artifact creature spell and the next Spacecraft spell you cast this turn have
/// undaunted." for {0}.
static UNDAUNTS: CardDef = card(
    "Costs Undaunts",
    &[Face {
        cost: mana("{0}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange::spell_costs(
                    Players::You,
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    SpellCost::NextUndaunted,
                ),
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange::spell_costs(
                    Players::You,
                    Filter::Subtype(Subtype::Spacecraft),
                    SpellCost::NextUndaunted,
                ),
                Duration::EndOfTurn,
            ),
        ]))],
        ..PERMANENT
    }],
);
/// A Spacecraft for {3}.
static CRAFT: CardDef = card(
    "Costs Craft",
    &[Face {
        cost: mana("{3}"),
        types: Types::ARTIFACT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Spacecraft])),
        ..PERMANENT
    }],
);
/// An artifact creature that is a Spacecraft, for {3}.
static LIVING_CRAFT: CardDef = card(
    "Costs Living Craft",
    &[Face {
        cost: mana("{3}"),
        types: Types::ARTIFACT.union(Types::CREATURE),
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Spacecraft])),
        power: Some(1),
        toughness: Some(1),
        ..PERMANENT
    }],
);

/// An artifact whose one mana ability has `cost` and makes `made`.
const fn rock(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ARTIFACT,
        abilities,
        ..PERMANENT
    }
}
/// "{1}, {T}: Add {U}{U}."
const FILTERS: &[Ability] = &[Ability::mana(
    Cost::of(mana("{1}"), &[CostPart::TAP]),
    ManaSet::of(ManaColor::Blue, 2),
)];
static SIGNET: CardDef = card("Costs Signet", &[rock(FILTERS)]);
/// A Signet that is no artifact.
static SPRING: CardDef = card(
    "Costs Spring",
    &[Face {
        abilities: FILTERS,
        ..PERMANENT
    }],
);
/// "{3}, {T}: Add {U}{U}{U}{U}."
static ENGINE_ROOM: CardDef = card(
    "Costs Engine Room",
    &[rock(&[Ability::mana(
        Cost::of(mana("{3}"), &[CostPart::TAP]),
        ManaSet::of(ManaColor::Blue, 4),
    )])],
);
/// "{2}, {T}, Sacrifice this artifact: Add {W}{U}."
static EGG: CardDef = card(
    "Costs Egg",
    &[rock(&[Ability::mana_of(
        Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &[Term::one(ManaColor::White), Term::one(ManaColor::Blue)],
    )])],
);
/// "{X}, {T}, Sacrifice this artifact: Add X mana in any combination of colors."
static ROCKETS: CardDef = card(
    "Costs Rockets",
    &[rock(&[Ability::mana_of(
        Cost::of(mana("{X}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &[Term::any_combination(Amount::X)],
    )])],
);
/// "{1}: Add one mana of any color." without a limit.
static PRISM: CardDef = card(
    "Costs Prism",
    &[rock(&[Ability::mana(
        Cost::mana(mana("{1}")),
        ManaSet::any_color(1),
    )])],
);
/// "{T}: Add one mana of any color. Activate only if you control three or more artifacts."
static OPAL: CardDef = card(
    "Costs Opal",
    &[rock(&[Ability::mana(
        Cost::part(&CostPart::TAP),
        ManaSet::any_color(1),
    )
    .only_if(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(3),
    ))])],
);
/// An enchantment with "{N}: You gain 1 life." for each N from 1 to 8.
static SINK: CardDef = card(
    "Costs Sink",
    &[Face {
        abilities: &[
            sink("{1}"),
            sink("{2}"),
            sink("{3}"),
            sink("{4}"),
            sink("{5}"),
            sink("{6}"),
            sink("{7}"),
            sink("{8}"),
        ],
        ..PERMANENT
    }],
);
const fn sink(cost: &'static str) -> Ability {
    Ability::activated(Cost::mana(mana(cost))).effect(&GAIN)
}
static GAIN: Effect = gain_life(you(), 1);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND,
    &BOSS,
    &ENGINE,
    &SHRINE,
    &MOX,
    &DISCOUNT,
    &BALM,
    &SIGNET,
    &SPRING,
    &ENGINE_ROOM,
    &EGG,
    &ROCKETS,
    &PRISM,
    &OPAL,
    &SINK,
    &UNDAUNTS,
    &CRAFT,
    &LIVING_CRAFT,
]);
const DECK: &Decklist = &[
    (20, ISLAND.name),
    (4, BOSS.name),
    (4, ENGINE.name),
    (4, SHRINE.name),
    (4, MOX.name),
    (4, DISCOUNT.name),
    (4, BALM.name),
    (4, SIGNET.name),
    (4, SPRING.name),
    (4, ENGINE_ROOM.name),
    (4, EGG.name),
    (4, ROCKETS.name),
    (4, PRISM.name),
    (4, OPAL.name),
    (4, SINK.name),
    (4, UNDAUNTS.name),
    (4, CRAFT.name),
    (4, LIVING_CRAFT.name),
];

fn game(islands: usize, permanents: &[&CardDef]) -> (Game, Vec<Slot>) {
    game_as(Profile::EXACT, islands, permanents)
}

fn game_as(profile: Profile, islands: usize, permanents: &[&CardDef]) -> (Game, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, profile);
    for _ in 0..islands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    let slots = permanents
        .iter()
        .map(|def| g.give(g.me, def.name, Zone::Battlefield))
        .collect();
    (g, slots)
}

fn ability(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

fn offers(g: &mut Game, option: Opt) -> bool {
    index_of(&g.current(), option).is_some()
}

/// Takes `option`, pays for it and lets everything on the stack resolve.
fn take(g: &mut Game, option: Opt) {
    g.pick(option);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// Casting one of `cards`, which are alike: the game offers one of them for all.
fn cast_one_of(g: &mut Game, cards: &[Slot]) -> Opt {
    let offered = (cards.iter()).find(|&&card| g.offers_cast(card));
    super::cast::cast(*offered.expect("one of the cards is offered"))
}

/// How many of the player's permanents are tapped.
fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

#[test]
fn only_the_first_ability_of_an_artifact_costs_less() {
    let (mut g, slots) = game(3, &[&BOSS, &ENGINE, &SHRINE]);
    take(&mut g, ability(slots[1], 0));
    assert_eq!(tapped(&g), 1);
    // Two Islands are left, and {3} costs {3} again.
    assert!(!offers(&mut g, ability(slots[1], 0)));

    // An ability of another permanent costs what it says and is not the first.
    let (mut g, slots) = game(4, &[&BOSS, &ENGINE, &SHRINE]);
    take(&mut g, ability(slots[2], 0));
    assert_eq!(tapped(&g), 3);
    take(&mut g, ability(slots[1], 0));
    assert_eq!(tapped(&g), 4);
}

/// "Even if the first ability you activated didn't cost any mana to begin with."
#[test]
fn a_free_ability_is_the_first() {
    let (mut g, slots) = game(2, &[&BOSS, &ENGINE]);
    assert!(offers(&mut g, ability(slots[1], 0)));
    take(&mut g, ability(slots[1], 2));
    assert!(!offers(&mut g, ability(slots[1], 0)));
}

/// The reduction is found again once X is announced (see CR 601.2b), though the activation has
/// begun and is itself the first of the turn by then.
#[test]
fn the_first_ability_keeps_its_reduction_through_x() {
    let (mut g, slots) = game(2, &[&BOSS, &ENGINE]);
    g.pick(ability(slots[1], 1));
    g.pick(Opt::Number(4));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(tapped(&g), 2);
    assert_eq!(life(&g), 24);
}

/// An ability begun before the mana abilities that pay for it is the first, and a mana ability of
/// an artifact that paid for a spell is the first of the later ones.
#[test]
fn a_mana_ability_of_an_artifact_counts() {
    let (mut g, slots) = game(0, &[&BOSS, &ENGINE, &MOX]);
    take(&mut g, ability(slots[1], 0));
    assert_eq!(tapped(&g), 1);

    let (mut g, slots) = game(0, &[&BOSS, &ENGINE, &MOX, &MOX]);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    assert!(offers(&mut g, ability(slots[1], 0)));
    take(&mut g, super::cast::cast(balm));
    assert_eq!(tapped(&g), 2);
    // One Island would pay for {3} less {2}, and three pay for {3}.
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    assert!(!offers(&mut g, ability(slots[1], 0)));
}

const GREEDY: Profile = Profile {
    payment: Payment::Greedy,
    ..Profile::EXACT
};
const MANUAL: Profile = Profile {
    payment: Payment::Manual,
    ..Profile::EXACT
};

/// The most generic mana that `islands` and `permanents` pay for one ability, under each kind of
/// payment. Pays it, and checks that a mana more is not offered.
#[track_caller]
fn pay_at_most(islands: usize, permanents: &[&CardDef], most: u8) {
    for profile in [Profile::EXACT, GREEDY, MANUAL] {
        let all: Vec<_> = [&BOSS, &SINK]
            .into_iter()
            .chain(permanents.iter().copied())
            .collect();
        let (mut g, slots) = game_as(profile, islands, &all);
        assert!(!offers(&mut g, ability(slots[1], most)), "{profile:?}");
        crate::facade::reference::check_references(&g.s, &g.t).unwrap();
        if most > 0 {
            take(&mut g, ability(slots[1], most - 1));
            assert_eq!(life(&g), 21, "{profile:?}");
        }
    }
}

/// "Notably, this does not exclude mana abilities."
#[test]
fn the_first_mana_ability_of_an_artifact_in_a_payment_costs_less() {
    pay_at_most(0, &[&SIGNET], 2);
    // The second takes {1} of what the first made.
    pay_at_most(0, &[&SIGNET, &SIGNET], 3);
    pay_at_most(0, &[&SIGNET, &SIGNET, &SIGNET], 4);
    // The Mox is tapped after the first, not before it.
    pay_at_most(0, &[&SIGNET, &MOX], 3);
    pay_at_most(1, &[&SIGNET, &MOX, &SIGNET], 5);
    // No artifact.
    pay_at_most(0, &[&SPRING], 0);
    pay_at_most(0, &[&SPRING, &SIGNET], 3);
}

/// An artifact tapped for the {1} that is left of the first one's price would itself be the first.
#[test]
fn no_artifact_pays_for_the_first_one() {
    pay_at_most(0, &[&ENGINE_ROOM, &MOX], 1);
    pay_at_most(1, &[&ENGINE_ROOM], 4);
    pay_at_most(1, &[&ENGINE_ROOM, &MOX], 5);
    // Three artifacts do pay the {3} it costs after them.
    pay_at_most(0, &[&ENGINE_ROOM, &MOX, &MOX, &MOX], 4);
    pay_at_most(0, &[&ENGINE_ROOM, &SIGNET, &MOX], 4);
}

#[test]
fn a_first_ability_that_sacrifices_or_has_no_limit_costs_less_once() {
    pay_at_most(0, &[&EGG], 2);
    pay_at_most(0, &[&EGG, &EGG], 2);
    pay_at_most(0, &[&PRISM], 1);
    pay_at_most(1, &[&PRISM], 2);
    pay_at_most(0, &[&ROCKETS], 2);
    pay_at_most(2, &[&ROCKETS], 4);
}

/// The Egg sacrificed first would leave two artifacts, too few for the Opal.
#[test]
fn a_condition_still_holds_after_the_first() {
    pay_at_most(0, &[&OPAL, &SIGNET, &MOX], 4);
    pay_at_most(0, &[&OPAL, &EGG, &MOX], 3);
}

/// The ability being paid for is the first, so the Signet that pays for it costs {1}.
#[test]
fn a_mana_ability_that_pays_for_an_artifacts_ability_is_not_the_first() {
    let (mut g, slots) = game(0, &[&BOSS, &ENGINE, &SIGNET]);
    assert!(!offers(&mut g, ability(slots[1], 0)));
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    take(&mut g, ability(slots[1], 0));
    // {0} is the first of the turn, and the Signet then makes nothing by itself.
    let (mut g, slots) = game(0, &[&BOSS, &ENGINE, &SIGNET, &SINK]);
    assert!(offers(&mut g, ability(slots[3], 1)));
    take(&mut g, ability(slots[1], 2));
    assert!(!offers(&mut g, ability(slots[3], 0)));
}

/// At priority, a player activates one mana ability at a time.
#[test]
fn the_first_mana_ability_costs_less_at_priority() {
    let taps = Profile {
        taps_mana: PlayerSet::EVERYONE,
        full_control: PlayerSet::EVERYONE,
        ..Profile::EXACT
    };
    let (mut g, slots) = game_as(taps, 0, &[&BOSS, &SIGNET, &ENGINE_ROOM]);
    let floating = |g: &Game| g.s.player(g.me).mana().amounts().iter().sum::<u8>();
    assert!(
        !offers(&mut g, ability(slots[2], 0)),
        "it still costs {{1}}"
    );
    g.pick(ability(slots[1], 0));
    assert_eq!(floating(&g), 2);
    assert!(!offers(&mut g, ability(slots[2], 0)), "now it costs {{3}}");

    let (mut g, slots) = game_as(taps, 1, &[&BOSS, &ENGINE_ROOM]);
    take(&mut g, ability(slots[1], 0));
    assert_eq!((floating(&g), tapped(&g)), (4, 2));
}

/// Every way to put together a few sources agrees with a search through each order of their
/// abilities.
#[test]
fn plans_with_a_first_ability_agree_with_the_brute_force() {
    let kinds = [
        &ISLAND,
        &MOX,
        &SIGNET,
        &SPRING,
        &ENGINE_ROOM,
        &EGG,
        &PRISM,
        &OPAL,
    ];
    for (i, &a) in kinds.iter().enumerate() {
        for (j, &b) in kinds.iter().enumerate().skip(i) {
            for (k, &c) in kinds.iter().enumerate().skip(j) {
                for &d in &kinds[k..] {
                    let all = [&BOSS, a, b, c, d];
                    let (mut g, _) = game(0, &all);
                    // The check reads nothing until the layer results are found again.
                    g.current();
                    assert!(!g.s.is_derived_stale());
                    let names = all.map(|def| def.name);
                    if let Err(wrong) = crate::facade::reference::check_references(&g.s, &g.t) {
                        panic!("{names:?}: {wrong:?}");
                    }
                }
            }
        }
    }
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn the_next_spell_costs_less_and_the_one_after_it_does_not() {
    let (mut g, _) = game(2, &[]);
    let me = g.me;
    let discount = g.give(me, DISCOUNT.name, Zone::Hand);
    let balms = [0; 2].map(|_| g.give(me, BALM.name, Zone::Hand));
    take(&mut g, super::cast::cast(discount));
    let spell = cast_one_of(&mut g, &balms);
    take(&mut g, spell);
    assert_eq!(tapped(&g), 1);
    assert!(balms.iter().all(|&balm| !g.offers_cast(balm)));
}

/// Two discounts that wait together both lower the same spell. One that is itself cast under
/// another uses that other up, though it has no generic mana to lower.
#[test]
fn discounts_add_up_and_a_free_spell_uses_one_up() {
    let (mut g, _) = game(1, &[]);
    let me = g.me;
    let discounts = [0; 2].map(|_| g.give(me, DISCOUNT.name, Zone::Hand));
    let balms = [0; 2].map(|_| g.give(me, BALM.name, Zone::Hand));
    // Both are on the stack before either resolves.
    for _ in discounts {
        let spell = cast_one_of(&mut g, &discounts);
        g.pick(spell);
        while g.current().kind != DecisionKind::Priority {
            g.choose(Choice(0));
        }
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    let spell = cast_one_of(&mut g, &balms);
    take(&mut g, spell);
    assert_eq!(tapped(&g), 0);
    assert!(balms.iter().all(|&balm| !g.offers_cast(balm)));

    let (mut g, _) = game(0, &[]);
    let me = g.me;
    let discounts = [0; 2].map(|_| g.give(me, DISCOUNT.name, Zone::Hand));
    let balm = g.give(me, BALM.name, Zone::Hand);
    for _ in discounts {
        let spell = cast_one_of(&mut g, &discounts);
        take(&mut g, spell);
    }
    assert!(!g.offers_cast(balm), "one {{1}} is left to pay");
}

/// A spell that both effects are about has two instances of undaunted, and each applies (see CR
/// 702.125c). Both end with it, and a spell that only one is about leaves the other.
#[test]
fn each_instance_of_undaunted_applies_to_the_next_spell_of_its_kind() {
    // What each spell in turn costs with one opponent.
    let costs = |spells: &[&CardDef]| -> Vec<usize> {
        let (mut g, _) = game(9, &[]);
        let undaunts = g.give(g.me, UNDAUNTS.name, Zone::Hand);
        take(&mut g, super::cast::cast(undaunts));
        (spells.iter())
            .map(|def| {
                let spell = g.give(g.me, def.name, Zone::Hand);
                let before = tapped(&g);
                take(&mut g, super::cast::cast(spell));
                tapped(&g) - before
            })
            .collect()
    };
    assert_eq!(costs(&[&LIVING_CRAFT, &CRAFT]), [1, 3]);
    assert_eq!(costs(&[&CRAFT, &LIVING_CRAFT, &CRAFT]), [2, 2, 3]);
}
