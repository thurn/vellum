//! Rule changes that stop activating the abilities of the permanents a filter accepts, as
//! "Activated abilities of artifacts can't be activated." does, with mana abilities, and
//! "Activated abilities of artifacts and creatures can't be activated unless they're mana
//! abilities." does, without them: what a player is offered at priority, and what they can pay
//! with.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::phrases::tap_and_sacrifice;
use vellum_card::{AbilitySources, Filter, Governed, Objects, Players, RuleChange, When};
use vellum_card::{Chosen, ChosenKind, CostAction, CostPart, Measure, Named};
use vellum_kernel::chosen::ChosenValue;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Cost, Face, ManaColor, ManaSet, ObjectAbility, Replacement, Types,
};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};
use vellum_kernel::Observation;

/// "Activated abilities of artifacts can't be activated.", as an enchantment.
static SILENCE: CardDef = vellum_card::definition::card(
    "Test Silence",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(Filter::Types(Types::ARTIFACT)),
                mana_abilities: true,
            },
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Activated abilities of artifacts and creatures can't be activated unless they're mana
/// abilities.", as an artifact.
static DAMPER: CardDef = vellum_card::definition::card(
    "Test Damper",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(Filter::Types(
                    Types::ARTIFACT.union(Types::CREATURE),
                )),
                mana_abilities: false,
            },
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Activated abilities of artifacts your opponents control can't be activated.", as an
/// enchantment: its filter is read for its controller.
static KARN: CardDef = vellum_card::definition::card(
    "Test Opponents' Silence",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                mana_abilities: true,
            },
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Artifacts' activated abilities with {T} in their costs can't be activated.", as an enchantment.
static TAP_BAN: CardDef = vellum_card::definition::card(
    "Test Tap Ban",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateTapAbilities(AbilitySources::Matching(Filter::Types(
                Types::ARTIFACT,
            ))),
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Your opponents can't activate planeswalkers' loyalty abilities.", as an enchantment.
static HUSH: CardDef = vellum_card::definition::card(
    "Test Hush",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::ActivateLoyaltyAbilities(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::PLANESWALKER),
            }),
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}: You gain 1 life." and "0: You gain 1 life."
const LIFE_FOR_TAP_OR_LOYALTY: &[Ability] = &[
    Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
    Ability::loyalty(0).effect(&gain_life(you(), 1)),
];

/// A planeswalker with an ability of each kind.
static WALKER: CardDef = vellum_card::definition::card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        abilities: LIFE_FOR_TAP_OR_LOYALTY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An artifact with the same abilities, which is no planeswalker.
static RELIC: CardDef = vellum_card::definition::card(
    "Test Relic",
    &[Face {
        types: Types::ARTIFACT,
        abilities: LIFE_FOR_TAP_OR_LOYALTY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You can't activate abilities that aren't mana abilities or loyalty abilities.", as an
/// enchantment.
static MUTE: CardDef = vellum_card::definition::card(
    "Test Mute",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ActivateAbilitiesExceptManaAndLoyalty(AbilitySources::Any),
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "+1: You gain 1 life." and "{0}: You gain 1 life.", a planeswalker with an ability of each
/// kind.
static SAGE: CardDef = vellum_card::definition::card(
    "Test Sage",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        abilities: &[
            Ability::loyalty(1).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(vellum_card::mana("{0}"))).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Cycling {0}", a card with an ability that works in a hand.
static CYCLER: CardDef = vellum_card::definition::card(
    "Test Cycler",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{9}"),
        abilities: &[Ability::cycling(vellum_card::mana("{0}"))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Suspend 1—{0}", a card with a special action.
static SUSPENDED: CardDef = vellum_card::definition::card(
    "Test Suspended",
    &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{9}"),
        abilities: &[
            Ability::suspend(1, vellum_card::mana("{0}")),
            vellum_card::prelude::SUSPEND_UPKEEP,
            vellum_card::prelude::SUSPEND_CAST,
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}: Add {W}.", an artifact.
static MOX: CardDef = vellum_card::definition::card(
    "Test Mox",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::White))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}, Sacrifice this artifact: Add {W}."
static PETAL: CardDef = vellum_card::definition::card(
    "Test Petal",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            tap_and_sacrifice(),
            ManaSet::one(ManaColor::White),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An artifact land: "{T}: Add {W}."
static VAULT: CardDef = vellum_card::definition::card(
    "Test Vault",
    &[Face {
        types: Types::ARTIFACT.union(Types::LAND),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::White))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}: You gain 1 life.", an artifact.
static LAMP: CardDef = vellum_card::definition::card(
    "Test Lamp",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Tap an untapped artifact you control: Add {U}."
static ARTIFICER: CardDef = vellum_card::definition::card(
    "Test Artificer",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(4),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::ARTIFACT),
                    measure: Measure::Count(1),
                    other: false,
                },
            )]),
            ManaSet::one(ManaColor::Blue),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "As this artifact enters, choose a card name. Activated abilities of sources with the
/// chosen name can't be activated unless they're mana abilities."
static NEEDLE: CardDef = vellum_card::definition::card(
    "Test Name Lock",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::ActivateAbilities {
                    sources: AbilitySources::Named(Named::Chosen),
                    mana_abilities: false,
                },
                when: When::Never,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {2}.
static TWO: CardDef = vellum_card::definition::card(
    "Test Two",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{2}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND, &SILENCE, &KARN, &DAMPER, &MOX, &PETAL, &VAULT, &LAMP, &TWO, &HUSH, &WALKER, &RELIC,
        &MUTE, &SAGE, &CYCLER, &SUSPENDED, &TAP_BAN, &ARTIFICER, &NEEDLE,
    ]);
    let deck = &[
        (20, LAND.name),
        (2, SILENCE.name),
        (2, KARN.name),
        (2, DAMPER.name),
        (2, MOX.name),
        (2, PETAL.name),
        (2, VAULT.name),
        (2, HUSH.name),
        (2, WALKER.name),
        (2, RELIC.name),
        (2, LAMP.name),
        (2, TWO.name),
        (2, MUTE.name),
        (2, SAGE.name),
        (2, CYCLER.name),
        (2, SUSPENDED.name),
        (2, TAP_BAN.name),
        (2, ARTIFICER.name),
        (2, NEEDLE.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// Brings the layers up to date after the test changed the board directly.
fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::default()).unwrap();
}

/// My game with a land and `source` on my battlefield, the {2} sorcery in my hand, and
/// `lock` on the other player's battlefield: their lock stops me too. The sorcery is castable
/// only if `source` makes mana.
fn paying_with(source: &str, lock: &str) -> (Game, Slot, Slot) {
    let mut g = game();
    g.give(g.me, LAND.name, Zone::Battlefield);
    let source = g.give(g.me, source, Zone::Battlefield);
    let two = g.give(g.me, TWO.name, Zone::Hand);
    g.give(g.them, lock, Zone::Battlefield);
    refresh(&mut g);
    (g, source, two)
}

fn offers_activating(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority
        && (0..d.len()).any(|i| {
            matches!(
                d.candidates.option(Choice(i as u16)),
                Some(Opt::Activate { slot: s, .. } | Opt::Mana { slot: s, .. }) if s == slot
            )
        })
}

#[test]
fn an_artifacts_mana_ability_cant_pay() {
    let (mut g, _, two) = paying_with(MOX.name, SILENCE.name);
    assert!(!g.offers_cast(two));
}

#[test]
fn an_artifact_that_sacrifices_itself_for_mana_cant_pay() {
    let (mut g, _, two) = paying_with(PETAL.name, SILENCE.name);
    assert!(!g.offers_cast(two));
}

#[test]
fn an_artifact_lands_mana_ability_cant_pay() {
    let (mut g, _, two) = paying_with(VAULT.name, SILENCE.name);
    assert!(!g.offers_cast(two));
}

#[test]
fn an_artifacts_mana_ability_pays_with_no_lock() {
    let (mut g, _, two) = paying_with(MOX.name, LAMP.name);
    assert!(g.offers_cast(two));
}

#[test]
fn a_lands_mana_ability_still_pays() {
    let (mut g, mox, two) = paying_with(MOX.name, SILENCE.name);
    g.give(g.me, LAND.name, Zone::Battlefield);
    refresh(&mut g);
    g.pick(cast(two));
    assert!(!g.s.object(mox).is_tapped());
    assert!(g.s.in_zone(Zone::Stack).contains(two));
}

#[test]
fn an_artifacts_other_ability_cant_be_activated() {
    let mut g = game();
    let lamp = g.give(g.me, LAMP.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Hand);
    assert!(offers_activating(&mut g, lamp));
    g.give(g.them, SILENCE.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!offers_activating(&mut g, lamp));
}

#[test]
fn a_lock_without_mana_abilities_leaves_them() {
    let (mut g, mox, two) = paying_with(MOX.name, DAMPER.name);
    assert!(g.offers_cast(two));
    let lamp = g.give(g.me, LAMP.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!offers_activating(&mut g, lamp));
    g.pick(cast(two));
    assert!(g.s.object(mox).is_tapped());
}

#[test]
fn the_lock_ends_when_its_permanent_leaves() {
    let (mut g, _, two) = paying_with(MOX.name, SILENCE.name);
    let silence =
        *g.s.battlefield()
            .iter()
            .find(|&&slot| g.s.definition_name(&g.t, slot) == SILENCE.name)
            .unwrap();
    g.s.move_object(&mut Sink::off(), silence, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&mut g);
    assert!(g.offers_cast(two));
}

#[test]
fn a_lock_read_for_its_controller_stops_only_their_opponents() {
    let (mut g, _, two) = paying_with(MOX.name, KARN.name);
    assert!(!g.offers_cast(two));
    // The other player's own artifact still makes mana for them.
    let mut g2 = game();
    g2.give(g2.me, LAND.name, Zone::Battlefield);
    g2.give(g2.me, MOX.name, Zone::Battlefield);
    let two = g2.give(g2.me, TWO.name, Zone::Hand);
    g2.give(g2.me, KARN.name, Zone::Battlefield);
    refresh(&mut g2);
    assert!(g2.offers_cast(two));
}

/// A ban on the loyalty abilities of planeswalkers stops those alone, and only for the players it
/// names: a planeswalker's other ability and another permanent's loyalty ability stay (see
/// CR 602.5).
#[test]
fn a_ban_on_planeswalkers_loyalty_abilities_stops_nothing_else() {
    for (mine, allowed) in [(true, true), (false, false)] {
        let mut g = game();
        let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
        let relic = g.give(g.me, RELIC.name, Zone::Battlefield);
        let holder = if mine { g.me } else { g.them };
        g.give(holder, HUSH.name, Zone::Battlefield);
        let d = g.current();
        let offers = |slot, n| {
            let ability = ObjectAbility::own(n);
            index_of(&d, Opt::Activate { slot, ability }).is_some()
        };
        assert_eq!(offers(walker, 1), allowed);
        assert!(offers(walker, 0) && offers(relic, 0) && offers(relic, 1));
    }
}

/// How many abilities of the object in `slot` the player with priority is offered.
fn abilities_offered(g: &mut Game, slot: Slot) -> usize {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    (0..d.len())
        .filter(|&i| {
            matches!(
                d.candidates.option(Choice::at(i)),
                Some(Opt::Activate { slot: s, .. }) if s == slot
            )
        })
        .count()
}

/// Of a planeswalker's two abilities the loyalty ability alone is left, and of a permanent and a
/// card in hand with no loyalty ability none is, while an artifact still makes mana.
#[test]
fn a_lock_on_all_but_mana_and_loyalty_abilities_is_asked_of_each_ability() {
    let (mut g, _, two) = paying_with(MOX.name, LAND.name);
    let lamp = g.give(g.me, LAMP.name, Zone::Battlefield);
    let sage = g.give(g.me, SAGE.name, Zone::Battlefield);
    let cycler = g.give(g.me, CYCLER.name, Zone::Hand);
    refresh(&mut g);
    assert_eq!(
        [lamp, sage, cycler].map(|s| abilities_offered(&mut g, s)),
        [1, 2, 1]
    );
    g.give(g.me, MUTE.name, Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(
        [lamp, sage, cycler].map(|s| abilities_offered(&mut g, s)),
        [0, 1, 0]
    );
    assert!(g.offers_cast(two));
}

#[test]
fn a_lock_on_all_but_mana_and_loyalty_abilities_is_for_the_players_it_names() {
    let mut g = game();
    let lamp = g.give(g.me, LAMP.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Hand);
    g.give(g.them, MUTE.name, Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(abilities_offered(&mut g, lamp), 1);
}

/// To suspend a card is a special action (see CR 116.2f), which no ban on activating stops.
#[test]
fn a_lock_on_all_but_mana_and_loyalty_abilities_leaves_special_actions() {
    let mut g = game();
    let card = g.give(g.me, SUSPENDED.name, Zone::Hand);
    assert_eq!(abilities_offered(&mut g, card), 1);
    g.give(g.me, MUTE.name, Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(abilities_offered(&mut g, card), 1);
}

/// Naming the card stops neither the special action nor offers it while also refusing it.
#[test]
fn a_lock_on_a_chosen_name_leaves_special_actions() {
    let mut g = game();
    let card = g.give(g.me, SUSPENDED.name, Zone::Hand);
    let needle = g.give(g.me, NEEDLE.name, Zone::Hand);
    g.pick(cast(needle));
    g.pass_both();
    let d = g.decide();
    let name = (0..d.len())
        .find(|&i| {
            matches!(d.candidates.option(Choice::at(i)), Some(Opt::Number(n))
                if ChosenValue::<crate::facade::layout::Small>::of_number(ChosenKind::CardName, n.into())
                    .unwrap()
                    .name(&g.t) == SUSPENDED.name)
        })
        .unwrap();
    g.choose(Choice::at(name));
    assert_eq!(abilities_offered(&mut g, card), 1);
    let refusal = crate::facade::engine::refusal(Observation::new(&g.s, g.me), &g.t, card);
    assert_eq!(refusal, None);
}

#[test]
fn a_ban_on_tap_abilities_stops_mana_abilities_with_a_tap_cost() {
    for source in [MOX.name, PETAL.name, VAULT.name] {
        let (mut g, _, two) = paying_with(source, TAP_BAN.name);
        assert!(!g.offers_cast(two), "{source}");
    }
}

#[test]
fn a_ban_on_tap_abilities_leaves_the_same_permanents_other_abilities() {
    let mut g = game();
    let relic = g.give(g.me, RELIC.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Hand);
    refresh(&mut g);
    assert_eq!(abilities_offered(&mut g, relic), 2);
    let ban = g.give(g.them, TAP_BAN.name, Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(abilities_offered(&mut g, relic), 1);
    g.s.move_object(&mut Sink::default(), ban, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&mut g);
    assert_eq!(abilities_offered(&mut g, relic), 2);
}

#[test]
fn an_outlet_taps_an_artifact_whose_own_mana_ability_is_stopped() {
    let (mut g, _, two) = paying_with(MOX.name, SILENCE.name);
    g.give(g.me, ARTIFICER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(g.offers_cast(two));
    let cost = vellum_card::mana("{2}");
    let nothing = crate::facade::mana::Paying::NOTHING;
    let expected = crate::facade::reference::reference_outlets(&g.s, &g.t, g.me, cost, nothing);
    assert_eq!(expected, Some(true));
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
}

/// Under "Activated abilities of artifacts can't be activated", an outlet that taps an artifact
/// can still tap a Pili-Pala-like artifact creature, but the outlet prefilter must not then let
/// that artifact untap with `{2}, {Q}` for mana of any color.
#[test]
fn locked_untapper_cannot_pay_through_outlet() {
    static UNTAPPER: CardDef = vellum_card::definition::card(
        "Test Untapper",
        &[Face {
            types: Types::ARTIFACT.union(Types::CREATURE),
            power: Some(1),
            toughness: Some(1),
            abilities: &[Ability::mana(
                Cost::of(vellum_card::mana("{2}"), &[CostPart::UNTAP]),
                ManaSet::any_color(1),
            )],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );
    static CARDS_LOCAL: CardTable = CardTable::new(&[&LAND, &SILENCE, &ARTIFICER, &UNTAPPER]);
    let deck = &[
        (20, LAND.name),
        (2, SILENCE.name),
        (2, ARTIFICER.name),
        (2, UNTAPPER.name),
    ];
    let mut g = Game::with(&CARDS_LOCAL, deck, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Hand);
    // Three untapped colorless-producing lands give {2} to pay the untap cost plus one spare.
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.give(g.me, SILENCE.name, Zone::Battlefield);
    g.give(g.me, ARTIFICER.name, Zone::Battlefield);
    let untapper = g.give(g.me, UNTAPPER.name, Zone::Battlefield);
    g.s.board().set_sick(untapper, false);
    refresh(&mut g);
    let green = vellum_card::mana("{G}");
    let nothing = crate::facade::mana::Paying::NOTHING;
    let scan = crate::facade::mana::payable(
        &g.s,
        &g.t,
        g.me,
        green,
        crate::facade::bitboard::Bitboard::EMPTY,
        nothing,
    )
    .unwrap();
    let expected = crate::facade::reference::reference_outlets(&g.s, &g.t, g.me, green, nothing);
    assert_eq!(expected, Some(false));
    assert!(!scan);
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
}

/// After a player pays to ignore an Aura's mana-ability lock (as Lost in Thought allows), the
/// sequence reference agrees that the enchanted creature's mana ability is unlocked.
#[test]
fn ignored_mana_lock_matches_sequence_reference() {
    static DORK: CardDef = vellum_card::definition::card(
        "Test Dork",
        &[Face {
            types: Types::CREATURE,
            power: Some(0),
            toughness: Some(1),
            abilities: &[Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Green))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );
    static SHACKLE: CardDef = vellum_card::definition::card(
        "Test Shackle",
        &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[
                Ability::spell().target(&vellum_card::TargetSpec::creature()),
                Ability::rule_change(&RuleChange {
                    players: Players::EachPlayer,
                    what: Governed::ActivateAbilities {
                        sources: AbilitySources::AttachedTo,
                        mana_abilities: true,
                    },
                    when: When::Never,
                }),
                Ability::pay_to_ignore_as_enchanted(Cost::of_parts(&[CostPart::exile(
                    1,
                    Zone::Graveyard,
                    Filter::Any,
                )])),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );
    static CARDS_LOCAL: CardTable = CardTable::new(&[&LAND, &DORK, &SHACKLE]);
    let deck = &[(20, LAND.name), (2, DORK.name), (2, SHACKLE.name)];
    let mut g = Game::with(&CARDS_LOCAL, deck, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Hand);
    let dork = g.give(g.me, DORK.name, Zone::Battlefield);
    g.s.board().set_sick(dork, false);
    let shackle = g.give(g.them, SHACKLE.name, Zone::Battlefield);
    let shackle_perm = g.s.permanent_at(shackle).unwrap();
    let dork_perm = g.s.permanent_at(dork).unwrap();
    g.s.attach(shackle_perm, dork_perm);
    g.give(g.me, LAND.name, Zone::Graveyard);
    refresh(&mut g);
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
    // Activate the Aura's pay-to-ignore ability from the enchanted creature's controller.
    g.pick(Opt::Activate {
        slot: shackle,
        ability: ObjectAbility::own(2),
    });
    g.pass_both();
    refresh(&mut g);
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
    let green = vellum_card::mana("{G}");
    let nothing = crate::facade::mana::Paying::NOTHING;
    let scan = crate::facade::mana::payable(
        &g.s,
        &g.t,
        g.me,
        green,
        crate::facade::bitboard::Bitboard::EMPTY,
        nothing,
    )
    .unwrap();
    assert!(scan);
}
