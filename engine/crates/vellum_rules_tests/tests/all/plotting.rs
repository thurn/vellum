//! Plotting the top card of a library, spells that become plotted as they resolve and abilities
//! that trigger as a card becomes plotted, with test-only cards.

use vellum_card::definition::{Shape, card, card_with_shape};
use vellum_card::effect::build::{exile, gain_life, sequence, you};
use vellum_card::prelude::{
    AbilityCost, AbilitySources, CostedAbilities, Effect, Governed, Objects, Players, RuleChange,
    StackEffect, Trigger, When, ZoneSet, mana,
};
use vellum_card::{PermitStatus, Zone as CardZone};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, Purpose, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const NOTHING: Face = Face::EMPTY.cost(ManaCost::NONE);

/// "The top card of your library has plot. The plot cost is equal to its mana cost. You may plot
/// nonland cards from the top of your library."
static RANGE: CardDef = card(
    "Test Range",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlotFromLibraryTop,
            when: When::AsUsual,
        })])],
);

/// "Plotting cards from your hand costs {2} less."
static CHEAP: CardDef = card(
    "Test Cheap Plots",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Plot,
                targeting: None,
            },
        ))])],
);

/// "Whenever you cast an instant or sorcery spell from your hand, exile that spell instead of
/// putting it into your graveyard as it resolves. If you do, it becomes plotted."
static MARKER: CardDef = card(
    "Test Marker",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::casts_from(
            Players::You,
            Filter::Types(Types::SORCERY.union(Types::INSTANT)),
            CardZone::Hand,
        ))
        .effect(&Effect::OnStack(StackEffect::PlotAsResolves(
            Objects::TriggeredOnIn(CardZone::Stack),
        )))])],
);

const GAIN: Ability = Ability::spell().effect(&gain_life(Players::You, 1));

/// "You gain 1 life."
static PLAIN: CardDef = card(
    "Test Plain",
    &[NOTHING.types(Types::SORCERY).abilities(&[GAIN])],
);
/// "You gain 1 life. Exile this spell."
static SELF_EXILE: CardDef = card(
    "Test Self Exile",
    &[NOTHING.types(Types::SORCERY).abilities(&[
        Ability::spell().effect(&sequence(&[gain_life(you(), 1), exile(Objects::This)]))
    ])],
);
/// "You gain 1 life. Rebound."
static REBOUND: CardDef = card(
    "Test Rebound",
    &[NOTHING
        .types(Types::SORCERY)
        .abilities(&[GAIN, Ability::rebound()])],
);
/// "You gain 1 life. Buyback {0}"
static BUYBACK: CardDef = card(
    "Test Buyback",
    &[Face {
        casting: &[CastingOption::Buyback(ManaCost::NONE)],
        ..NOTHING.types(Types::SORCERY).abilities(&[GAIN])
    }],
);
/// A creature with an Adventure that has its controller gain 1 life.
static ADVENTURE: CardDef = card_with_shape(
    "Test Adventurer",
    Shape::Adventure,
    &[
        Face {
            power: Some(2),
            toughness: Some(2),
            ..NOTHING
                .types(Types::CREATURE)
                .for_shape(Shape::Adventure, FaceIx::FRONT)
        },
        NOTHING
            .named("Test Errand")
            .types(Types::SORCERY)
            .abilities(&[GAIN])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

/// {1}{W/P}, "When this card becomes plotted, you gain 1 life."
static PHYREXIAN: CardDef = card(
    "Test Phyrexian",
    &[Face::EMPTY
        .cost(mana("{1}{W/P}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::triggered(&Trigger::BECOMES_PLOTTED)
            .in_zones(ZoneSet::EXILE)
            .effect(&gain_life(Players::You, 1))])],
);
/// {X}{W}.
static WITH_X: CardDef = card(
    "Test X",
    &[Face::EMPTY.cost(mana("{X}{W}")).types(Types::SORCERY)],
);
/// A card with no mana cost and "Plot {3}".
static COSTLESS: CardDef = card(
    "Test Costless",
    &[Face {
        has_mana_cost: false,
        ..Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::plot(mana("{3}"))])
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &RANGE,
    &CHEAP,
    &MARKER,
    &PLAIN,
    &SELF_EXILE,
    &REBOUND,
    &BUYBACK,
    &ADVENTURE,
    &PHYREXIAN,
    &WITH_X,
    &COSTLESS,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Range"),
    (1, "Test Cheap Plots"),
    (2, "Test Marker"),
    (1, "Test Plain"),
    (1, "Test Self Exile"),
    (1, "Test Rebound"),
    (1, "Test Buyback"),
    (1, "Test Adventurer"),
    (1, "Test Phyrexian"),
    (1, "Test X"),
    (1, "Test Costless"),
];

/// A game whose starting player has `permanents` and `lands` untapped lands.
fn with(permanents: &[&str], lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in permanents {
        g.give(g.me, name, Zone::Battlefield);
    }
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

fn plots(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), Opt::PlotTop(slot)).is_some()
}

fn activates(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| {
        matches!(d.candidates.option(Choice(i as u16)), Some(Opt::Activate { slot: s, .. }) if s == slot)
    })
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

/// Whether the card in `slot` is in exile and plotted, for its owner to cast.
fn plotted(g: &Game, slot: Slot) -> bool {
    let permissions: Vec<_> = (g.s.cast_permissions())
        .filter(|p| p.card.slot == slot)
        .collect();
    assert!(permissions.len() <= 1, "plotted once at most");
    g.s.object(slot).zone() == Zone::Exile
        && permissions
            .iter()
            .any(|p| p.terms.status == PermitStatus::Plotted && p.terms.player == g.me)
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn the_top_nonland_card_is_plotted_for_its_mana_cost_with_no_x() {
    let mut g = with(&["Test Range"], 1);
    let land = g.on_top(g.me, LAND.name);
    assert!(!plots(&mut g, land), "a land is not plotted");
    let card = g.on_top(g.me, WITH_X.name);
    assert!(plots(&mut g, card));
    g.pick(Opt::PlotTop(card));
    assert!(plotted(&g, card));
    assert_eq!(tapped(&g), 1);
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.turn().priority(), g.me);
}

#[test]
fn a_card_is_plotted_from_a_library_only_as_a_sorcery_and_when_paid_for() {
    let mut g = with(&["Test Range"], 0);
    let card = g.on_top(g.me, WITH_X.name);
    assert!(!plots(&mut g, card), "nothing pays {{W}}");
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(plots(&mut g, card));
    g.main(g.them);
    g.s.board().set_priority(g.me);
    assert!(!plots(&mut g, card), "not in another player's turn");
}

/// CR 118.6: a card with no mana cost has an unpayable plot cost, and its own plot ability works.
#[test]
fn a_card_with_no_mana_cost_is_plotted_only_for_its_own_plot_cost() {
    let mut g = with(&["Test Range", "Test Cheap Plots"], 2);
    let card = g.on_top(g.me, COSTLESS.name);
    assert!(!plots(&mut g, card));
    // The reduction is of plotting from a hand.
    assert!(!activates(&mut g, card), "{{3}} from a library");
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(activates(&mut g, card));

    let mut g = with(&["Test Cheap Plots"], 1);
    let top = g.on_top(g.me, COSTLESS.name);
    assert!(
        !activates(&mut g, top),
        "no effect lets it be plotted there"
    );
    let card = g.give(g.me, COSTLESS.name, Zone::Hand);
    assert!(activates(&mut g, card), "{{3}} less {{2}} from a hand");
}

/// CR 107.4f: "a cost that can be paid either with one mana of its color or by paying 2 life."
#[test]
fn a_phyrexian_symbol_of_the_plot_cost_may_be_paid_with_life() {
    let mut g = with(&["Test Range"], 2);
    let card = g.on_top(g.me, PHYREXIAN.name);
    let before = life(&g);
    g.pick(Opt::PlotTop(card));
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::PhyrexianCost);
    g.pick(Opt::Number(1));
    assert_eq!(tapped(&g), 1);
    assert!(plotted(&g, card));
    assert_eq!(life(&g), before - 2);
    assert_eq!(g.s.stack().len(), 1, "it becomes plotted, and triggers");
    // Nobody can respond, so the decisions go on past the ability's resolution.
    g.decide();
    assert_eq!(life(&g), before - 2 + 1);

    // With one land only life pays the symbol, so nothing is asked.
    let mut g = with(&["Test Range"], 1);
    let card = g.on_top(g.me, PHYREXIAN.name);
    g.pick(Opt::PlotTop(card));
    assert!(plotted(&g, card));
    assert_eq!(life(&g), before - 2);
}

/// Casts `card` from the hand with one or two markers and resolves everything.
fn resolved(markers: &[&str], name: &str, how: impl Fn(Slot) -> Opt) -> (Game, Slot) {
    let mut g = with(markers, 0);
    let card = g.give(g.me, name, Zone::Hand);
    g.pick(how(card));
    for _ in 0..12 {
        let d = g.decide();
        if g.s.stack().is_empty() || g.is_paused() {
            break;
        }
        if d.kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    (g, card)
}

#[test]
fn a_marked_spell_is_plotted_once_as_it_resolves() {
    for markers in [&["Test Marker"][..], &["Test Marker", "Test Marker"]] {
        let (g, card) = resolved(markers, PLAIN.name, cast);
        assert!(plotted(&g, card));
    }
}

#[test]
fn a_marked_spell_that_exiles_itself_is_not_plotted() {
    let (g, card) = resolved(&["Test Marker"], SELF_EXILE.name, cast);
    assert_eq!(g.s.object(card).zone(), Zone::Exile);
    assert!(!plotted(&g, card));
}

/// How a card is cast from a hand.
type How = fn(Slot) -> Opt;

/// CR 616.1: the spell's controller chooses which of two replacements says where it goes.
#[test]
fn the_controller_chooses_between_plotting_and_the_spells_own_replacement() {
    let buyback = |slot| Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    let adventure = |slot| Opt::Cast {
        slot,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    };
    let cases: [(&str, How, Zone); 3] = [
        (REBOUND.name, cast, Zone::Exile),
        (BUYBACK.name, buyback, Zone::Hand),
        (ADVENTURE.name, adventure, Zone::Exile),
    ];
    for (name, how, elsewhere) in cases {
        for plot in [false, true] {
            let (mut g, card) = resolved(&["Test Marker"], name, how);
            let d = g.decide();
            assert_eq!(d.prompt.purpose, Purpose::Replace, "{name}: {d:?}");
            assert_eq!((d.player, d.len()), (g.me, 2));
            let marker = *(g.s.battlefield().iter())
                .find(|&&slot| g.s.definition_name(&g.t, slot) == MARKER.name)
                .unwrap();
            let shown = if plot { marker } else { card };
            let choice = object_index(&d, shown)
                .or_else(|| index_of(&d, Opt::Object(shown)))
                .unwrap();
            g.choose(choice);
            assert_eq!(plotted(&g, card), plot, "{name}");
            if !plot {
                assert_eq!(g.s.object(card).zone(), elsewhere, "{name}");
            }
        }
    }
}
