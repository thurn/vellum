//! What other cards do with foretell (CR 702.143): foretelling for less and on any player's turn, a
//! trigger on foretelling, mana for it, foretell given to the cards in a hand, and the number of
//! foretold cards a player owns. Tested with test-only cards.

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, nonland};
use vellum_card::{
    Ability, AbilityCost, AbilitySources, ActionSet, AlsoPays, Amount, CardDef, CastingKind,
    CastingOption, Castings, CostedAbilities, Effect, Face, FaceIx, Filter, Governed, LayerSpec,
    ManaColor, ManaCost, ManaRestriction, ManaSet, Modification, ObjectAbility, Objects,
    PermitStatus, PlayerRules, Players, RuleChange, SpellCost, Trigger, Types, When, Words,
    ZoneSet, mana,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::decision::{Choice, Opt};
use crate::facade::filter::Evaluate as _;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

static GAIN_ONE: Effect = gain_life(Players::You, 1);

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const ENCHANTMENT: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// {9}, "You gain 1 life. Foretell {W}".
static PRINTED: CardDef = card(
    "Told Printed",
    &[Face {
        cost: mana("{9}"),
        abilities: &[Ability::spell().effect(&GAIN_ONE), Ability::foretell()],
        casting: &[CastingOption::Foretell(mana("{W}"))],
        ..INSTANT
    }],
);
/// {3}{W}{W}, "You gain 1 life."
static PLAIN: CardDef = card(
    "Told Plain",
    &[Face {
        cost: mana("{3}{W}{W}"),
        abilities: &[Ability::spell().effect(&GAIN_ONE)],
        ..INSTANT
    }],
);
/// {1}{W}, "You gain 1 life."
static CHEAP: CardDef = card(
    "Told Cheap",
    &[Face {
        cost: mana("{1}{W}"),
        abilities: &[Ability::spell().effect(&GAIN_ONE)],
        ..INSTANT
    }],
);
static GENERIC: CardDef = card(
    "Told Generic",
    &[Face {
        cost: mana("{2}"),
        abilities: &[Ability::spell().effect(&GAIN_ONE)],
        ..INSTANT
    }],
);
/// {X}{W}, "You gain X life."
static WITH_X: CardDef = card(
    "Told X",
    &[Face {
        cost: mana("{X}{W}"),
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::X,
        })],
        ..INSTANT
    }],
);
/// "You gain 1 life.", with no mana cost.
static COSTLESS: CardDef = card(
    "Told Costless",
    &[Face {
        has_mana_cost: false,
        abilities: &[Ability::spell().effect(&GAIN_ONE)],
        ..INSTANT
    }],
);
/// "Plot {2}".
static PLOTTER: CardDef = card(
    "Told Plotter",
    &[Face {
        cost: mana("{9}"),
        abilities: &[
            Ability::spell().effect(&GAIN_ONE),
            Ability::plot(mana("{2}")),
        ],
        ..INSTANT
    }],
);

static LESS: RuleChange = RuleChange::ability_costs(
    Players::You,
    AbilityCost {
        sources: AbilitySources::Any,
        mana_abilities: false,
        less: 1,
        min_mana: 0,
        more: 0,
        only: CostedAbilities::Foretell,
        targeting: None,
    },
);
static ANY_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::FORETELL_ANY_TURN),
    when: When::AsUsual,
};
/// "Foretelling cards from your hand costs {1} less and can be done on any player's turn."
static CHARGER: CardDef = card(
    "Told Charger",
    &[Face {
        abilities: &[
            Ability::rule_change(&LESS),
            Ability::rule_change(&ANY_TURN).in_paragraph_before(),
        ],
        ..ENCHANTMENT
    }],
);
/// "Whenever you foretell a card, you gain 1 life."
static WATCHER: CardDef = card(
    "Told Watcher",
    &[Face {
        abilities: &[Ability::triggered(&Trigger::foretells(Players::You)).effect(&GAIN_ONE)],
        ..ENCHANTMENT
    }],
);
/// "Each nonland card in your hand without foretell has foretell. Its foretell cost is equal to its
/// mana cost reduced by {2}."
static TEACHER: CardDef = card(
    "Told Teacher",
    &[Face {
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::You),
                Filter::InZone(vellum_card::Zone::Hand),
                Filter::Not(&Filter::HasForetell),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        })],
        grants: &[Ability::foretell_for_less()],
        ..ENCHANTMENT
    }],
);
/// "Instant spells cost {1} more to cast."
static TAX_RULE: RuleChange = RuleChange::spell_costs(
    Players::EachPlayer,
    Filter::Types(Types::INSTANT),
    SpellCost::More(1),
);
static TAX: CardDef = card(
    "Told Tax",
    &[Face {
        abilities: &[Ability::rule_change(&TAX_RULE)],
        ..ENCHANTMENT
    }],
);

static FOR_FORETELL: ManaRestriction = ManaRestriction {
    cast: Filter::HasForetell,
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::FORETELL),
    rider: None,
};
/// "{T}: Add {W}. Spend this mana only to foretell a card from your hand or cast a spell that has
/// foretell."
static HARBINGER: CardDef = card(
    "Told Harbinger",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&FOR_FORETELL)
        ])],
);
static FOR_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    also: AlsoPays::AbilitiesOfSources(&Filter::Any),
    ..FOR_FORETELL
};
/// "{T}: Add {W}. Spend this mana only to activate abilities."
static BATTERY: CardDef = card(
    "Told Battery",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&FOR_ABILITIES)
        ])],
);

static FORETOLD: Amount = Amount::Count(&Objects::All {
    zone: vellum_card::Zone::Exile,
    filter: Filter::All(&[Filter::Foretold, Filter::Owned(&Players::You)]),
});
/// 1/1, "This creature gets +1/+1 for each foretold card you own in exile."
static COUNTER: CardDef = card(
    "Told Counter",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&FORETOLD, &FORETOLD)],
        })],
        ..ENCHANTMENT
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &PRINTED, &PLAIN, &CHEAP, &GENERIC, &COSTLESS, &WITH_X, &PLOTTER, &CHARGER, &WATCHER,
    &TEACHER, &TAX, &HARBINGER, &BATTERY, &COUNTER,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, PRINTED.name),
    (2, PLAIN.name),
    (2, CHEAP.name),
    (2, GENERIC.name),
    (2, COSTLESS.name),
    (2, WITH_X.name),
    (2, PLOTTER.name),
    (2, CHARGER.name),
    (2, WATCHER.name),
    (2, TEACHER.name),
    (2, TAX.name),
    (4, HARBINGER.name),
    (4, BATTERY.name),
    (2, COUNTER.name),
];

/// A game whose starting player has `permanents` and `lands` lands, in their main phase.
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

/// The special actions of the card in `slot` that are offered now.
fn actions_of(g: &mut Game, slot: Slot) -> Vec<Opt> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .filter(|o| matches!(o, Opt::Activate { slot: s, .. } if *s == slot))
        .collect()
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    !actions_of(g, slot).is_empty()
}

fn foretell(g: &mut Game, slot: Slot) {
    let actions = actions_of(g, slot);
    assert_eq!(actions.len(), 1, "{actions:?}");
    g.pick(actions[0]);
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
}

/// The casts of the card in `slot` that are offered now.
fn casts_of(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast { slot: s, costs, .. }) if s == slot => Some(costs),
            _ => None,
        })
        .collect()
}

/// Plays on to the other player's turn, untaps everything and gives the starting player priority.
fn to_their_turn(g: &mut Game) {
    let turn = g.s.turn().number();
    for _ in 0..60 {
        let d = g.decide();
        if g.s.turn().number() != turn {
            break;
        }
        g.choose(index_of(&d, Opt::Pass).unwrap_or(Choice(0)));
    }
    assert_ne!(g.s.turn().number(), turn, "the next turn");
    for slot in g.s.battlefield().to_vec() {
        g.s.board().set_tapped(slot, false);
    }
    g.main(g.them);
    g.s.board().set_priority(g.me);
}

/// Leaves `n` of the starting player's lands untapped.
fn untapped(g: &mut Game, n: usize) {
    let lands: Vec<Slot> = (g.s.battlefield().iter().copied())
        .filter(|&s| g.s.definition_name(&g.t, s) == LAND.name)
        .collect();
    for (i, slot) in lands.into_iter().enumerate() {
        g.s.board().set_tapped(slot, i >= n);
    }
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&s| g.s.object(s).is_tapped())
        .count()
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn foretelling_costs_less_for_each_permanent_that_says_so_and_nothing_else_does() {
    for (chargers, lands) in [(0, 2), (1, 1), (2, 0)] {
        let mut g = with(&vec![CHARGER.name; chargers], lands);
        let slot = g.give(g.me, PRINTED.name, Zone::Hand);
        let plotter = g.give(g.me, PLOTTER.name, Zone::Hand);
        assert_eq!(offered(&mut g, plotter), lands == 2, "plotting costs {{2}}");
        if lands > 0 {
            untapped(&mut g, lands - 1);
            assert!(!offered(&mut g, slot), "one land too few with {chargers}");
            untapped(&mut g, lands);
        }
        foretell(&mut g, slot);
        assert_eq!(tapped(&g), lands);
        // The foretell cost is still {W}.
        to_their_turn(&mut g);
        assert_eq!(casts_of(&mut g, slot).len(), usize::from(lands > 0));
    }
}

#[test]
fn a_card_is_foretold_on_the_other_players_turn_only_under_the_rule() {
    for charged in [false, true] {
        let mut g = with(&vec![CHARGER.name; usize::from(charged)], 2);
        let slot = g.give(g.me, PRINTED.name, Zone::Hand);
        let theirs = g.give(g.them, PRINTED.name, Zone::Hand);
        for _ in 0..2 {
            g.give(g.them, LAND.name, Zone::Battlefield);
        }
        // Their opponent has no such rule, so they foretell nothing in this turn.
        g.s.board().set_priority(g.them);
        assert!(!offered(&mut g, theirs));
        g.main(g.them);
        g.s.board().set_priority(g.me);
        let plotter = g.give(g.me, PLOTTER.name, Zone::Hand);
        assert_eq!(offered(&mut g, slot), charged);
        assert!(!offered(&mut g, plotter), "plotting keeps its own timing");
        if charged {
            foretell(&mut g, slot);
            assert!(casts_of(&mut g, slot).is_empty(), "not in the same turn");
        }
    }
}

#[test]
fn foretelling_triggers_and_plotting_and_casting_the_card_do_not() {
    let mut g = with(&[WATCHER.name], 4);
    let slot = g.give(g.me, PRINTED.name, Zone::Hand);
    let plotter = g.give(g.me, PLOTTER.name, Zone::Hand);
    foretell(&mut g, slot);
    g.current();
    assert_eq!(g.s.stack().len(), 1, "the trigger");
    g.pass_both();
    assert_eq!(life(&g), 21);
    foretell(&mut g, plotter);
    g.current();
    assert!(g.s.stack().is_empty());
    to_their_turn(&mut g);
    let costs = casts_of(&mut g, slot)[0];
    g.pick(cast(slot, costs));
    assert_eq!(g.s.stack().len(), 1, "the spell alone");
}

fn cast(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

#[test]
fn a_card_given_foretell_is_cast_for_its_mana_cost_less_two_after_the_giver_left() {
    let mut g = with(&[TEACHER.name, TAX.name], 5);
    let teacher = (g.s.battlefield().iter().copied())
        .find(|&s| g.s.definition_name(&g.t, s) == TEACHER.name)
        .expect("the teacher");
    let plain = g.give(g.me, PLAIN.name, Zone::Hand);
    let cheap = g.give(g.me, CHEAP.name, Zone::Hand);
    let printed = g.give(g.me, PRINTED.name, Zone::Hand);
    let land = g.give(g.me, LAND.name, Zone::Hand);
    let theirs = g.give(g.them, PLAIN.name, Zone::Hand);
    assert!(!offered(&mut g, land) && !offered(&mut g, theirs));
    let own = actions_of(&mut g, printed);
    assert!(
        matches!(
            own[..],
            [Opt::Activate {
                ability: ObjectAbility::Own(_),
                ..
            }]
        ),
        "a card with foretell is not given another: {own:?}"
    );
    foretell(&mut g, plain);
    foretell(&mut g, cheap);
    assert_eq!(tapped(&g), 4);
    assert!(casts_of(&mut g, plain).is_empty(), "not in the same turn");
    let status = |g: &Game, slot| {
        (g.s.cast_permissions())
            .find(|p| p.card.slot == slot)
            .map(|p| p.terms.status)
    };
    assert_eq!(status(&g, plain), Some(PermitStatus::ForetoldForLess));
    crate::facade::replacement::event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        teacher,
        Zone::Graveyard,
        crate::facade::replacement::event::Reason::Destroy,
    )
    .unwrap();
    to_their_turn(&mut g);
    // {1}{W}{W} and {W}, each {1} more for the tax: the reduction is of the foretell cost, so {1}{W}
    // does not lose the tax's {1} too.
    untapped(&mut g, 3);
    assert!(casts_of(&mut g, plain).is_empty());
    untapped(&mut g, 1);
    assert!(casts_of(&mut g, cheap).is_empty());
    untapped(&mut g, 2);
    assert_eq!(casts_of(&mut g, cheap).len(), 1);
    untapped(&mut g, 4);
    let costs = casts_of(&mut g, plain);
    assert_eq!(costs.len(), 1, "{costs:?}");
    let kinds = costs[0].kinds(PLAIN.front(), g.t.keyed_grants());
    assert!(kinds.contains(CastingKind::Foretell));
    g.pick(cast(plain, costs[0]));
    assert_eq!(tapped(&g), 5, "four lands, and the fifth tapped before");
    g.pass_both();
    assert_eq!(life(&g), 21);
    assert_eq!(g.s.object(plain).zone(), Zone::Graveyard);
}

/// The {2} that comes off the mana cost comes off the mana for X once it is announced (see CR
/// 107.3a and CR 118.7a), and never off the {W}.
#[test]
fn the_reduction_of_a_given_foretell_cost_reaches_the_mana_for_x() {
    let mut g = with(&[TEACHER.name], 3);
    let slot = g.give(g.me, WITH_X.name, Zone::Hand);
    foretell(&mut g, slot);
    to_their_turn(&mut g);
    untapped(&mut g, 2);
    let costs = casts_of(&mut g, slot)[0];
    g.pick(cast(slot, costs));
    let d = g.current();
    let values: Vec<_> = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .collect();
    assert_eq!(
        values.len(),
        4,
        "X from 0 to 3 with {{W}} and one more: {values:?}"
    );
    g.pick(values[3]);
    g.current();
    assert_eq!(tapped(&g), 3, "two lands, and the third tapped before");
    g.pass_both();
    assert_eq!(life(&g), 23);
}

/// "You can't cast it" is all that a card with no mana cost gets (see CR 118.6): it has foretell,
/// whose cost can't be paid.
#[test]
fn a_card_with_no_mana_cost_is_foretold_and_never_cast() {
    let mut g = with(&[TEACHER.name], 5);
    let slot = g.give(g.me, COSTLESS.name, Zone::Hand);
    foretell(&mut g, slot);
    assert_eq!(vellum_rules::cost_from_exile(&g.s, &g.t, g.me, slot), None);
    to_their_turn(&mut g);
    assert!(casts_of(&mut g, slot).is_empty());
}

#[test]
fn mana_for_foretelling_pays_for_that_and_for_spells_that_have_foretell() {
    let mut g = with(&[HARBINGER.name, HARBINGER.name], 0);
    let slot = g.give(g.me, PRINTED.name, Zone::Hand);
    let plotter = g.give(g.me, PLOTTER.name, Zone::Hand);
    let cheap = g.give(g.me, CHEAP.name, Zone::Hand);
    assert!(!offered(&mut g, plotter), "plotting is another action");
    assert!(casts_of(&mut g, cheap).is_empty());
    foretell(&mut g, slot);
    assert_eq!(tapped(&g), 2);
    to_their_turn(&mut g);
    assert_eq!(casts_of(&mut g, slot).len(), 1);
}

/// A special action is no activated ability (see CR 116.2), so mana for the abilities of sources
/// pays for neither foretelling nor plotting.
#[test]
fn mana_for_activated_abilities_does_not_pay_for_a_special_action() {
    let mut g = with(&[BATTERY.name, BATTERY.name], 0);
    let slot = g.give(g.me, PRINTED.name, Zone::Hand);
    let plotter = g.give(g.me, PLOTTER.name, Zone::Hand);
    assert!(!offered(&mut g, slot) && !offered(&mut g, plotter));
}

#[test]
fn a_creature_counts_the_foretold_cards_its_controller_owns() {
    let mut g = with(&[COUNTER.name], 4);
    let creature = (g.s.battlefield().iter().copied())
        .find(|&s| g.s.definition_name(&g.t, s) == COUNTER.name)
        .expect("the creature");
    let power = |g: &mut Game| {
        g.current();
        vellum_kernel::Number::to_i64(g.s.power(&g.t, creature))
    };
    let first = g.give(g.me, PRINTED.name, Zone::Hand);
    let second = g.give(g.me, PRINTED.name, Zone::Hand);
    let plotter = g.give(g.me, PLOTTER.name, Zone::Exile);
    let is = |g: &Game, filter: Filter, slot| filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE);
    assert_eq!(power(&mut g), 1, "a card in exile that is not foretold");
    assert!(is(&g, Filter::HasForetell, first) && !is(&g, Filter::Foretold, first));
    assert!(!is(&g, Filter::HasForetell, plotter) && !is(&g, Filter::Foretold, plotter));
    foretell(&mut g, first);
    assert_eq!(power(&mut g), 2);
    assert!(is(&g, Filter::Foretold, first));
    assert!(
        !is(&g, Filter::HasForetell, first),
        "a face-down card has no abilities"
    );
    foretell(&mut g, second);
    assert_eq!(power(&mut g), 3);
    to_their_turn(&mut g);
    let costs = casts_of(&mut g, first)[0];
    let option = cast(first, costs);
    assert!(index_of(&g.current(), option).is_some());
    g.pick(option);
    assert_eq!(power(&mut g), 2, "a spell is no foretold card");
}

#[test]
fn a_foretold_card_given_its_cost_shows_what_it_will_cost() {
    let mut g = with(&[TEACHER.name], 5);
    let plain = g.give(g.me, PLAIN.name, Zone::Hand);
    foretell(&mut g, plain);
    let generic = g.give(g.me, GENERIC.name, Zone::Hand);
    foretell(&mut g, generic);
    let shown = |g: &Game, player, slot| vellum_rules::cost_from_exile(&g.s, &g.t, player, slot);
    let zero = ManaCost::NONE.map_generic(u64::from);
    let less = ManaCost::new(1, [2, 0, 0, 0, 0, 0]).map_generic(u64::from);
    assert_eq!(shown(&g, g.me, plain), Some(less));
    assert_eq!(shown(&g, g.me, generic), Some(zero));
    assert_eq!(shown(&g, g.them, plain), None);
    assert_eq!(shown(&g, g.them, generic), None);
    to_their_turn(&mut g);
    assert_eq!(shown(&g, g.me, plain), Some(less));
    assert_eq!(shown(&g, g.me, generic), Some(zero));
}
