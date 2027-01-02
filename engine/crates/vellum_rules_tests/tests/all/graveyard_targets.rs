//! "Cards in graveyards can't be the targets of spells or abilities." ([CR 115.1]), with test-only
//! cards. And a fixed number of targets "from a single graveyard", or X of one target player's
//! graveyard (see CR 601.2c).
//!
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151

use vellum_card::effect::build::{destroy, exile, nth_target, return_to_hand, target};
use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, Governed, Players, RuleChange, TargetKind, TargetSpec, Types,
    When, card, mana,
};
use vellum_card::{
    Amount, Comparison, Modal, Mode, ModeCount, Objects, Stat, StatValue, Subtype, SubtypeWord,
    SubtypeWords, Subtypes, Trigger,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::card::Purpose;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const fn ban(players: Players) -> RuleChange {
    RuleChange {
        players,
        what: Governed::TargetGraveyardCards,
        when: When::Never,
    }
}

/// "Cards in graveyards can't be the targets of spells or abilities."
static BAN: CardDef = card(
    "Test Grave Ward",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ban(Players::EachPlayer))])],
);

/// "Cards in graveyards can't be the targets of spells or abilities your opponents control."
static ONE_SIDED: CardDef = card(
    "Test One-Sided Ward",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ban(Players::EachOpponent))])],
);

/// {0} instant: "Return target creature card from a graveyard to its owner's hand."
static RETURN: CardDef = card(
    "Test Return",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target()))])],
);

/// {0} instant: "Exile two target cards from a single graveyard."
static EXILE_TWO: CardDef = card(
    "Test Exile Two",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::exactly(2, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile(target()))])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

/// {X} instant: "Exile X target cards from target player's graveyard."
static EXILE_X: CardDef = card(
    "Test Exile X",
    &[Face::EMPTY
        .cost(mana("{X}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
            ])
            .effect(&exile(nth_target(1)))])],
);

/// "When this creature dies, return another target creature card with lesser toughness from your graveyard
/// to your hand."
static ELDER: CardDef = card(
    "Test Elder",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 4)
        .abilities(&[Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::graveyard_card(Filter::stat(
                    Stat::Toughness,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::Toughness(Objects::TriggeredOn)),
                ))
                .other_than_that(),
            )
            .effect(&return_to_hand(target()))])],
);

/// {0} instant: "Destroy target creature."
static KILL: CardDef = card(
    "Test Kill",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);

/// {X} instant: "Choose both —
/// • Destroy target creature.
/// • Exile X target cards from target player's graveyard."
static MODAL_EXILE_X: CardDef = card(
    "Test Modal Exile X",
    &[Face::EMPTY
        .cost(mana("{X}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(&Modal::choose(
            ModeCount::exactly(2),
            &[
                Mode::new(&destroy(target()), &[TargetSpec::creature()]),
                Mode::new(
                    &exile(nth_target(1)),
                    &[
                        TargetSpec::player(),
                        TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Any)
                            .owned_by_target(0),
                    ],
                ),
            ],
        ))])],
);

static ARCANE: Filter = Filter::SubtypeWord(SubtypeWord::new(Subtype::Arcane));
const ARCANE_TYPE: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Arcane]));

/// {X} Instant — Arcane: "Destroy target creature."
static ARCANE_KILL_X: CardDef = card(
    "Test Arcane Kill X",
    &[Face {
        cost: mana("{X}"),
        types: Types::INSTANT,
        subtypes: ARCANE_TYPE,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {X} Instant — Arcane: "Exile X target cards from target player's graveyard."
/// Splice onto Arcane {0}.
static SPLICE_EXILE_X: CardDef = card(
    "Test Splice Exile X",
    &[Face {
        cost: mana("{X}"),
        types: Types::INSTANT,
        subtypes: ARCANE_TYPE,
        abilities: &[
            Ability::spell()
                .targeting(&[
                    TargetSpec::player(),
                    TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Any)
                        .owned_by_target(0),
                ])
                .effect(&exile(nth_target(1))),
            Ability::splice_onto(&ARCANE, mana("{0}")),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &BAN,
    &ONE_SIDED,
    &RETURN,
    &EXILE_TWO,
    &EXILE_X,
    &MODAL_EXILE_X,
    &ARCANE_KILL_X,
    &SPLICE_EXILE_X,
    &BEAR,
    &ELDER,
    &KILL,
    &LAND,
]);

const DECK: &Decklist = &[
    (2, BAN.name),
    (2, ONE_SIDED.name),
    (4, RETURN.name),
    (4, EXILE_TWO.name),
    (4, EXILE_X.name),
    (2, MODAL_EXILE_X.name),
    (2, ARCANE_KILL_X.name),
    (2, SPLICE_EXILE_X.name),
    (4, BEAR.name),
    (2, ELDER.name),
    (2, KILL.name),
    (16, LAND.name),
];

/// The ban covers every graveyard, stops its own controller too, and ends with the permanent.
#[test]
fn no_card_in_a_graveyard_can_be_targeted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, RETURN.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Graveyard);
    g.give(g.them, BEAR.name, Zone::Graveyard);
    assert!(g.offers_cast(spell));
    let ban = g.give(g.me, BAN.name, Zone::Battlefield);
    assert!(!g.offers_cast(spell));
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        ban,
        Zone::Exile,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert!(g.offers_cast(spell));
}

/// A target chosen before the ban began is illegal as the spell resolves (see CR 608.2b).
#[test]
fn a_target_chosen_before_the_ban_is_illegal() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, RETURN.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Graveyard);
    g.give(g.them, BEAR.name, Zone::Graveyard);
    g.pick(cast(spell));
    g.pick_object(bear);
    g.give(g.them, BAN.name, Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// The players of the rule are those whose spells it stops.
#[test]
fn a_ban_on_opponents_leaves_its_controllers_spells() {
    for (mine, offered) in [(true, true), (false, false)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let spell = g.give(g.me, RETURN.name, Zone::Hand);
        g.give(g.me, BEAR.name, Zone::Graveyard);
        let holder = if mine { g.me } else { g.them };
        g.give(holder, ONE_SIDED.name, Zone::Battlefield);
        assert_eq!(g.offers_cast(spell), offered);
    }
}

/// One card in each of two graveyards is not "two target cards from a single graveyard", and a
/// graveyard with only one is no place for the first target.
#[test]
fn a_fixed_number_of_targets_comes_from_one_graveyard() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, EXILE_TWO.name, Zone::Hand);
    let mine = g.give(g.me, BEAR.name, Zone::Graveyard);
    let theirs = g.give(g.them, BEAR.name, Zone::Graveyard);
    assert!(!g.offers_cast(spell));
    let other = g.give(g.them, LAND.name, Zone::Graveyard);
    g.pick(cast(spell));
    let d = g.current();
    assert!(object_index(&d, mine).is_none());
    g.pick_object(theirs);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(other);
    }
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(theirs).zone(), Zone::Exile);
    assert_eq!(g.s.object(other).zone(), Zone::Exile);
}

/// X is at most what one graveyard holds, not all of them together, and only a player whose
/// graveyard holds X cards may be chosen.
#[test]
fn x_cards_come_from_a_graveyard_that_holds_x() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, EXILE_X.name, Zone::Hand);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let mine = g.give(g.me, BEAR.name, Zone::Graveyard);
    let theirs = [
        g.give(g.them, BEAR.name, Zone::Graveyard),
        g.give(g.them, LAND.name, Zone::Graveyard),
    ];
    g.pick(cast(spell));
    let x = g.current();
    assert_eq!(x.kind, DecisionKind::X);
    assert_eq!(x.len(), 3, "0, 1 or 2: {x:?}");
    g.pick(Opt::Number(2));
    while g.current().kind == DecisionKind::Target {
        g.choose(crate::facade::Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    for card in theirs {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
}

/// With every graveyard empty the spell is still cast, with an X of 0.
#[test]
fn x_is_zero_with_every_graveyard_empty() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, EXILE_X.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// "Lesser toughness" compares with the creature that died, as it last existed: with a +1/+1
/// counter it had 5, so another card of the same name, whose toughness is 4, is a target. The
/// card that died is no target.
#[test]
fn a_target_has_lesser_toughness_than_the_creature_that_died() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let elder = g.give(g.me, ELDER.name, Zone::Battlefield);
    let on = g.s.current(g.s.object_ref(elder)).unwrap();
    let _added =
        g.s.add_counters(on, CounterKind::PlusOne, 1, false)
            .unwrap();
    let other = g.give(g.me, ELDER.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Graveyard);
    let kill = g.give(g.me, KILL.name, Zone::Hand);
    g.pick(cast(kill));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(elder);
    }
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    assert!(object_index(&d, elder).is_none());
    g.pick_object(other);
    g.pass_both();
    assert_eq!(g.s.object(other).zone(), Zone::Hand);
    assert_eq!(g.s.object(elder).zone(), Zone::Graveyard);
}

/// In a modal spell whose second mode exiles X target cards from target player's graveyard,
/// choosing that player only offers players whose graveyard holds at least X cards.
#[test]
fn modal_x_cards_come_from_a_graveyard_that_holds_x() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, MODAL_EXILE_X.name, Zone::Hand);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let mine = g.give(g.me, BEAR.name, Zone::Graveyard);
    let theirs = [
        g.give(g.them, BEAR.name, Zone::Graveyard),
        g.give(g.them, LAND.name, Zone::Graveyard),
    ];
    g.pick(cast(spell));
    while g.current().kind == DecisionKind::Mode {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.current().kind, DecisionKind::X);
    g.pick(Opt::Number(2));
    // First target is the creature in mode 0; it may be chosen automatically as the only creature.
    if object_index(&g.current(), bear).is_some() {
        g.pick_object(bear);
    }
    // Only `g.them` holds 2 cards, so the engine selects them automatically and moves directly
    // to the cards in their graveyard.
    let cards = g.current();
    assert_eq!(cards.kind, DecisionKind::Target);
    assert!(object_index(&cards, mine).is_none());
    for card in theirs {
        assert!(object_index(&cards, card).is_some());
    }
    while g.current().kind == DecisionKind::Target {
        g.choose(crate::facade::Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    for card in theirs {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
}

/// In a spliced card that exiles X target cards from target player's graveyard, choosing that
/// player only offers players whose graveyard holds at least X cards.
#[test]
fn spliced_x_cards_come_from_a_graveyard_that_holds_x() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let host = g.give(g.me, ARCANE_KILL_X.name, Zone::Hand);
    let splice = g.give(g.me, SPLICE_EXILE_X.name, Zone::Hand);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let mine = g.give(g.me, BEAR.name, Zone::Graveyard);
    let theirs = [
        g.give(g.them, BEAR.name, Zone::Graveyard),
        g.give(g.them, LAND.name, Zone::Graveyard),
    ];
    g.pick(cast(host));
    assert_eq!(g.current().prompt.purpose, Purpose::Splice);
    g.pick(Opt::Object(splice));
    if g.current().prompt.purpose == Purpose::Splice {
        g.pick(Opt::Done);
    }
    assert_eq!(g.current().kind, DecisionKind::X);
    g.pick(Opt::Number(2));
    // First target is the creature of the host spell; it may be chosen automatically as the only creature.
    if object_index(&g.current(), bear).is_some() {
        g.pick_object(bear);
    }
    // Only `g.them` holds 2 cards, so the engine selects them automatically and moves directly
    // to the cards in their graveyard.
    let cards = g.current();
    assert_eq!(cards.kind, DecisionKind::Target);
    assert!(object_index(&cards, mine).is_none());
    for card in theirs {
        assert!(object_index(&cards, card).is_some());
    }
    while g.current().kind == DecisionKind::Target {
        g.choose(crate::facade::Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    for card in theirs {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
}
