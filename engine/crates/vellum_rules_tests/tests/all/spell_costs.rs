//! Static rule changes to what a spell costs, tested directly with test-only cards
//! ([CR 601.2f]): "The total cost is the mana cost or
//! alternative cost (as determined in rule 601.2b), plus all additional costs and cost
//! increases, and minus all cost reductions."
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_card::definition::Shape;
use vellum_card::{
    CastingOption, Castings, ChosenKind, CostPart, FaceIx, Governed, ManaColor, ManaCost, Players,
    Replacement, RuleChange, SpellCost, When, mana,
};

use crate::facade::card::{Ability, CardDef, Colors, Face, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::state::{Pending, TurnStep, Zone};
use crate::facade::{
    CardTable, GameTable, Opt, Profile, State, continuous::layers, continuous::rule_change,
};
use vellum_kernel::format::Format;

use super::cast::{Game, cast, index_of};
use super::events::find;
use super::named::naming;
use super::{DUAL, LAND};

/// "Spells you cast cost {2} less to cast."
static DISCOUNT_RULE: RuleChange =
    RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(2));
/// "Instant spells your opponents cast cost {1} more to cast."
static TAX_RULE: RuleChange = RuleChange::spell_costs(
    Players::EachOpponent,
    Filter::Types(Types::INSTANT),
    SpellCost::More(1),
);

static DISCOUNT: CardDef = CardDef {
    name: "Test Discount",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&DISCOUNT_RULE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static TAX: CardDef = CardDef {
    name: "Test Tax",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&TAX_RULE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// "Each spell that would cost less than three mana to cast costs three mana to cast."
static FLOOR_RULE: RuleChange =
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::AtLeast(3));
static FLOOR: CardDef = CardDef {
    name: "Test Floor",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&FLOOR_RULE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static CARDS: CardTable = CardTable::new(&[&LAND, &DISCOUNT, &TAX, &FLOOR]);

/// An instant and a sorcery, as faces a rule change is asked about.
static INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};
static SORCERY: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// A game in which P0 controls `card`, and the slot of a card of P0's library, "this" of the
/// spell whose cost is asked (the faces asked about have no abilities).
fn with_permanent_of(card: &'static str) -> (GameTable, State, vellum_kernel::Slot) {
    let deck: &[(u8, &str)] = &[(1, card), (9, "Test Land")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let permanent = find(&s, &t, Seat::P0, card);
    s.board().place(permanent, Zone::Battlefield).unwrap();
    layers::refresh(
        &mut s,
        &t,
        &mut crate::facade::replacement::event::Sink::off(),
    )
    .unwrap();
    let spell = find(&s, &t, Seat::P0, "Test Land");
    (t, s, spell)
}

/// {`generic`}{U}.
fn blue(generic: u64) -> ManaCost<u64> {
    ManaCost::new(0, [0, 1, 0, 0, 0, 0]).map_generic(|_| generic)
}

/// A reduction takes generic mana only, and never below none ([CR 601.2f]): "If the mana
/// component of the total cost is reduced to nothing by cost reduction effects, it is
/// considered to be {0}. It can't be reduced to less than {0}." It is for "you", the
/// controller of the permanent.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[test]
fn a_reduction_takes_generic_mana_down_to_none() {
    let (t, s, spell) = with_permanent_of("Test Discount");
    let cost = |player, generic| {
        rule_change::spell_cost(
            &s,
            &t,
            player,
            spell,
            &SORCERY,
            Castings::NONE,
            0,
            blue(generic),
        )
        .unwrap()
    };
    assert_eq!(cost(Seat::P0, 3), blue(1));
    assert_eq!(cost(Seat::P0, 1), blue(0));
    assert_eq!(cost(Seat::P1, 3), blue(3));
}

/// An increase is for the players and the spells it names: here each opponent of the
/// permanent's controller, and instants.
#[test]
fn an_increase_is_for_the_players_and_spells_it_names() {
    let (t, s, spell) = with_permanent_of("Test Tax");
    let cost = |player, face| {
        rule_change::spell_cost(&s, &t, player, spell, face, Castings::NONE, 0, blue(1)).unwrap()
    };
    assert_eq!(cost(Seat::P1, &INSTANT), blue(2));
    assert_eq!(cost(Seat::P1, &SORCERY), blue(1));
    assert_eq!(cost(Seat::P0, &INSTANT), blue(1));
}

/// A floor counts the whole total, X at its value as the total already has it, and makes up
/// the difference in generic mana: a spell cast for no mana costs three, and one that costs
/// three or more already costs what it did.
#[test]
fn a_floor_makes_up_the_total_in_generic_mana() {
    let (t, s, spell) = with_permanent_of("Test Floor");
    let cost = |player, cost| {
        rule_change::spell_cost(&s, &t, player, spell, &SORCERY, Castings::NONE, 0, cost).unwrap()
    };
    assert_eq!(
        cost(Seat::P1, ManaCost::default()),
        ManaCost::generic(3).map_generic(u64::from)
    );
    assert_eq!(cost(Seat::P0, blue(0)), blue(2));
    assert_eq!(cost(Seat::P0, blue(2)), blue(2));
    assert_eq!(cost(Seat::P0, blue(4)), blue(4));
}

static NAMED_TAX_RULE: RuleChange = RuleChange::spell_costs(
    Players::EachPlayer,
    Filter::Chosen(ChosenKind::CardName),
    SpellCost::More(3),
);
static NAMED_TAX: CardDef = vellum_card::definition::card(
    "Test Named Tax",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
            Ability::rule_change(&NAMED_TAX_RULE),
        ])],
);

static NAMED_SPELL: CardDef = vellum_card::definition::card(
    "Test Named Spell",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(1))],
);
static OTHER_SPELL: CardDef = vellum_card::definition::card(
    "Test Other Spell",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(1))],
);
static ALTERNATIVE: CardDef = vellum_card::definition::card(
    "Test Alternative",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(5))
        .casting(&[CastingOption::Alternative {
            condition: None,
            cost: ManaCost::NONE,
            parts: &[CostPart::Life(1)],
        }])],
);
const SPLIT: Shape = Shape::Split { fuse: false };
const HALF: Face = Face::EMPTY.types(Types::SORCERY).cost(ManaCost::generic(1));
static SPLIT_SPELL: CardDef = vellum_card::definition::card_with_shape(
    "Test Left // Test Right",
    SPLIT,
    &[
        Face {
            name: "Test Left",
            ..HALF
        }
        .for_shape(SPLIT, FaceIx::FRONT),
        Face {
            name: "Test Right",
            ..HALF
        }
        .for_shape(SPLIT, FaceIx::BACK),
    ],
);
static NAMED_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &NAMED_TAX,
    &NAMED_SPELL,
    &OTHER_SPELL,
    &ALTERNATIVE,
    &SPLIT_SPELL,
]);

fn named_game() -> Game {
    let deck = &[
        (9, LAND.name),
        (9, NAMED_TAX.name),
        (1, NAMED_SPELL.name),
        (1, OTHER_SPELL.name),
        (1, ALTERNATIVE.name),
        (1, SPLIT_SPELL.name),
    ];
    let game = Game::with(&NAMED_CARDS, deck, Profile::EXACT);
    assert!(game.t.can(vellum_kernel::table::Capability::SameName));
    game
}

fn choose_tax_name(game: &mut Game, name: &str) {
    let tax = game.give(game.me, NAMED_TAX.name, Zone::Hand);
    game.pick(cast(tax));
    game.pass_both();
    let decision = game.current();
    game.choose(naming(&game.t, &decision, name));
}

#[test]
fn two_permanents_naming_a_spell_each_increase_its_cost() {
    let mut game = named_game();
    choose_tax_name(&mut game, NAMED_SPELL.name);
    let named = game.give(game.me, NAMED_SPELL.name, Zone::Hand);
    let other = game.give(game.me, OTHER_SPELL.name, Zone::Hand);
    let lands: Vec<_> = (0..4)
        .map(|_| game.give(game.me, LAND.name, Zone::Battlefield))
        .collect();
    assert!(game.offers_cast(named), "one tax makes the spell cost four");

    choose_tax_name(&mut game, NAMED_SPELL.name);
    assert!(
        !game.offers_cast(named),
        "two taxes make the spell cost seven"
    );
    assert!(game.offers_cast(other), "the other spell still costs one");

    let lands: Vec<_> = lands
        .into_iter()
        .chain((0..3).map(|_| game.give(game.me, LAND.name, Zone::Battlefield)))
        .collect();
    game.pick(cast(named));
    assert!(
        lands
            .into_iter()
            .all(|land| game.s.object(land).is_tapped())
    );
}

#[test]
fn a_named_split_half_does_not_change_the_other_halfs_cost() {
    let mut game = named_game();
    choose_tax_name(&mut game, "Test Right");
    let split = game.give(game.me, SPLIT_SPELL.name, Zone::Hand);
    let first = game.give(game.me, LAND.name, Zone::Battlefield);

    let back = Opt::Cast {
        slot: split,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    };
    let priority = game.current();
    assert!(index_of(&priority, cast(split)).is_some());
    assert!(index_of(&priority, back).is_none());
    assert_eq!(vellum_rules::cost_in_hand(&game.s, &game.t, split), None);

    let lands: Vec<_> = std::iter::once(first)
        .chain((0..3).map(|_| game.give(game.me, LAND.name, Zone::Battlefield)))
        .collect();
    assert!(index_of(&game.current(), back).is_some());
    game.pick(back);
    assert!(
        lands
            .into_iter()
            .all(|land| game.s.object(land).is_tapped())
    );
}

#[test]
fn the_named_tax_adds_three_mana_to_an_alternative_cost() {
    let mut game = named_game();
    choose_tax_name(&mut game, ALTERNATIVE.name);
    let spell = game.give(game.me, ALTERNATIVE.name, Zone::Hand);
    let alternative = Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    let first = game.give(game.me, LAND.name, Zone::Battlefield);
    let second = game.give(game.me, LAND.name, Zone::Battlefield);
    assert!(!game.offers_cast(spell));
    let third = game.give(game.me, LAND.name, Zone::Battlefield);
    assert!(index_of(&game.current(), alternative).is_some());
    game.pick(alternative);
    for land in [first, second, third] {
        assert!(game.s.object(land).is_tapped());
    }
}

/// "White spells you cast cost {W} more to cast.", and the same of blue.
static WHITE_MORE: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::Colors(Colors::WHITE),
    SpellCost::MoreColoredMana(&mana("{W}")),
);
static BLUE_MORE: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::Colors(Colors::BLUE),
    SpellCost::MoreColoredMana(&mana("{U}")),
);
const fn artifact(rule: &'static [Ability]) -> Face {
    Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::NONE)
        .abilities(rule)
}
static WHITE_LEECH: CardDef = vellum_card::definition::card(
    "Test White Leech",
    &[artifact(&[Ability::rule_change(&WHITE_MORE)])],
);
static BLUE_LEECH: CardDef = vellum_card::definition::card(
    "Test Blue Leech",
    &[artifact(&[Ability::rule_change(&BLUE_MORE)])],
);
/// A white and blue sorcery that may be cast for 1 life instead.
static WHITE_BLUE: CardDef = vellum_card::definition::card(
    "Test White Blue",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .colors(Colors::WHITE.union(Colors::BLUE))
        .cost(mana("{W}{U}"))
        .casting(&[CastingOption::Alternative {
            condition: None,
            cost: ManaCost::NONE,
            parts: &[CostPart::Life(1)],
        }])],
);
/// "As an additional cost to cast blue spells, you may pay 2 life. Those spells cost {U} less to cast
/// if you paid life this way. This effect reduces only the amount of blue mana you pay."
static BLUE_FOR_LIFE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LifeForLess {
        spells: Filter::Colors(Colors::BLUE),
        color: ManaColor::Blue,
    },
    when: When::AsUsual,
};
static LIFE_PAYER: CardDef = vellum_card::definition::card(
    "Test Life Payer",
    &[artifact(&[Ability::rule_change(&BLUE_FOR_LIFE)])],
);
/// "Blue spells you cast cost {U} less to cast."
static BLUE_LESS: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::Colors(Colors::BLUE),
    SpellCost::LessMana(&mana("{U}")),
);
static BLUE_DISCOUNT: CardDef = vellum_card::definition::card(
    "Test Blue Discount",
    &[artifact(&[Ability::rule_change(&BLUE_LESS)])],
);
const BLUE_SORCERY: Face = Face::EMPTY.types(Types::SORCERY).colors(Colors::BLUE);
static HYBRID_BLUE: CardDef =
    vellum_card::definition::card("Test Hybrid Blue", &[BLUE_SORCERY.cost(mana("{W/U}"))]);
static PHYREXIAN_BLUE: CardDef =
    vellum_card::definition::card("Test Phyrexian Blue", &[BLUE_SORCERY.cost(mana("{U/P}"))]);
static TWO_BLUE: CardDef =
    vellum_card::definition::card("Test Two Blue", &[BLUE_SORCERY.cost(mana("{1}{U}"))]);
const WHITE_HALF: Face = Face::EMPTY
    .types(Types::SORCERY)
    .colors(Colors::WHITE)
    .cost(mana("{W}"));
/// A split card with a white half and a colorless one.
static HALF_WHITE: CardDef = vellum_card::definition::card_with_shape(
    "Test White // Test Plain",
    SPLIT,
    &[
        Face {
            name: "Test White",
            ..WHITE_HALF
        }
        .for_shape(SPLIT, FaceIx::FRONT),
        Face {
            name: "Test Plain",
            ..HALF
        }
        .for_shape(SPLIT, FaceIx::BACK),
    ],
);
static LEECH_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DUAL,
    &DISCOUNT,
    &WHITE_LEECH,
    &BLUE_LEECH,
    &WHITE_BLUE,
    &HALF_WHITE,
    &LIFE_PAYER,
    &BLUE_DISCOUNT,
    &HYBRID_BLUE,
    &PHYREXIAN_BLUE,
    &TWO_BLUE,
]);

fn leech_game() -> Game {
    let deck: &[(u8, &str)] = &[
        (8, LAND.name),
        (8, DUAL.name),
        (2, DISCOUNT.name),
        (2, WHITE_LEECH.name),
        (1, BLUE_LEECH.name),
        (1, WHITE_BLUE.name),
        (1, HALF_WHITE.name),
        (1, LIFE_PAYER.name),
        (1, BLUE_DISCOUNT.name),
        (1, HYBRID_BLUE.name),
        (1, PHYREXIAN_BLUE.name),
        (1, TWO_BLUE.name),
    ];
    Game::with(&LEECH_CARDS, deck, Profile::EXACT)
}

fn alternatively(slot: vellum_kernel::Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Each permanent adds its symbol, also to an alternative cost, and a spell of two colors pays for
/// both. A generic reduction leaves the symbols ([CR 601.2f]).
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[test]
fn an_increase_of_colored_mana_is_paid_with_its_colors() {
    let mut game = leech_game();
    let me = game.me;
    for name in [WHITE_LEECH.name, BLUE_LEECH.name, DISCOUNT.name] {
        game.give(me, name, Zone::Battlefield);
    }
    let spell = game.give(me, WHITE_BLUE.name, Zone::Hand);
    game.current();
    assert_eq!(
        vellum_rules::cost_in_hand(&game.s, &game.t, spell),
        Some(mana("{W}{W}{U}{U}").map_generic(u64::from))
    );
    let mut lands = vec![game.give(me, DUAL.name, Zone::Battlefield)];
    for _ in 0..3 {
        lands.push(game.give(me, LAND.name, Zone::Battlefield));
    }
    // {W}{U} pays the alternative cost, but one source of blue does not pay {W}{W}{U}{U}.
    let decision = game.current();
    assert!(index_of(&decision, alternatively(spell)).is_some());
    assert!(index_of(&decision, cast(spell)).is_none());
    lands.push(game.give(me, DUAL.name, Zone::Battlefield));
    assert!(index_of(&game.current(), cast(spell)).is_some());
    game.pick(cast(spell));
    let tapped = |land: &&vellum_kernel::Slot| game.s.object(**land).is_tapped();
    assert_eq!(lands.iter().filter(tapped).count(), 4);
}

#[test]
fn an_alternative_cost_needs_the_added_colors() {
    let mut game = leech_game();
    let me = game.me;
    for name in [WHITE_LEECH.name, WHITE_LEECH.name, BLUE_LEECH.name] {
        game.give(me, name, Zone::Battlefield);
    }
    let spell = game.give(me, WHITE_BLUE.name, Zone::Hand);
    for _ in 0..3 {
        game.give(me, LAND.name, Zone::Battlefield);
    }
    assert!(index_of(&game.current(), alternatively(spell)).is_none());
    game.give(me, DUAL.name, Zone::Battlefield);
    let decision = game.current();
    assert!(index_of(&decision, alternatively(spell)).is_some());
    game.pick(alternatively(spell));
    assert_eq!(game.s.object(spell).zone(), Zone::Stack);
}

/// The increase is of the caster's own spells, by the color of the half being cast, and also of a
/// spell cast without paying its mana cost.
#[test]
fn an_increase_of_colored_mana_reads_the_spell_being_cast() {
    let mut game = leech_game();
    let (me, them) = (game.me, game.them);
    game.give(me, WHITE_LEECH.name, Zone::Battlefield);
    let split = game.give(me, HALF_WHITE.name, Zone::Hand);
    game.current();
    let plain = Face {
        cost: ManaCost::generic(1),
        ..SORCERY
    };
    let white = Face {
        colors: Colors::WHITE,
        cost: mana("{W}"),
        ..SORCERY
    };
    let cost = |player, face: &Face, cost: ManaCost| {
        let cost = cost.map_generic(u64::from);
        let none = Castings::NONE;
        rule_change::spell_cost(&game.s, &game.t, player, split, face, none, 0, cost).unwrap()
    };
    let wide = |cost: ManaCost| cost.map_generic(u64::from);
    assert_eq!(cost(me, &white, white.cost), wide(mana("{W}{W}")));
    assert_eq!(cost(me, &white, ManaCost::NONE), wide(mana("{W}")));
    assert_eq!(cost(me, &plain, plain.cost), wide(plain.cost));
    assert_eq!(cost(them, &white, white.cost), wide(white.cost));

    let back = Opt::Cast {
        slot: split,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    };
    game.give(me, LAND.name, Zone::Battlefield);
    let decision = game.current();
    assert!(index_of(&decision, back).is_some());
    assert!(index_of(&decision, cast(split)).is_none());
    game.give(me, LAND.name, Zone::Battlefield);
    assert!(index_of(&game.current(), cast(split)).is_some());
}

/// Life that pays for blue symbols pays for an added one too, and is then the whole cost: an increase
/// is no minimum that the cost is kept at.
#[test]
fn life_pays_for_an_added_symbol() {
    let mut game = leech_game();
    let me = game.me;
    for name in [BLUE_LEECH.name, LIFE_PAYER.name] {
        game.give(me, name, Zone::Battlefield);
    }
    let spell = game.give(me, WHITE_BLUE.name, Zone::Hand);
    let life = game.s.player(me).life();
    let decision = game.current();
    assert!(index_of(&decision, alternatively(spell)).is_some());
    game.pick(alternatively(spell));
    for _ in 0..4 {
        if !matches!(game.s.pending(), Pending::Casting(_)) {
            break;
        }
        game.choose(crate::facade::Choice(0));
    }
    // One life for the alternative cost and two for {U}.
    assert_eq!(game.s.player(me).life(), life - 3);
    assert_eq!(game.s.object(spell).zone(), Zone::Stack);
}

/// Life pays for the added {U}, which leaves a hybrid symbol for white mana and a Phyrexian one for
/// more life.
#[test]
fn life_pays_for_an_added_symbol_before_one_that_can_be_paid_otherwise() {
    for (name, lands) in [(HYBRID_BLUE.name, 1), (PHYREXIAN_BLUE.name, 0)] {
        let mut game = leech_game();
        let me = game.me;
        for name in [BLUE_LEECH.name, LIFE_PAYER.name] {
            game.give(me, name, Zone::Battlefield);
        }
        for _ in 0..lands {
            game.give(me, LAND.name, Zone::Battlefield);
        }
        let spell = game.give(me, name, Zone::Hand);
        assert!(game.offers_cast(spell), "{name}");
    }
}

/// A reduction that takes away the one blue symbol leaves none for life to pay for, and the generic
/// mana is still to be paid.
#[test]
fn life_pays_for_no_symbol_that_a_reduction_took() {
    let mut game = leech_game();
    let me = game.me;
    for name in [BLUE_DISCOUNT.name, LIFE_PAYER.name] {
        game.give(me, name, Zone::Battlefield);
    }
    let spell = game.give(me, TWO_BLUE.name, Zone::Hand);
    assert!(!game.offers_cast(spell));
    game.give(me, LAND.name, Zone::Battlefield);
    assert!(game.offers_cast(spell));
}
