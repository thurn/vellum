//! Noncreature artifacts that can't be enchanted and that other players can't gain control of while the
//! creature that says so is untapped ([`Governed::BecomeEnchanted`] and [`Governed::GainControl`]), a
//! creature that one player may target as though it didn't have shroud ([`Governed::IgnoreShroud`]), and
//! damage to an enchanted creature that is dealt to its controller ([`Rewrite::DealtToItsController`]),
//! with test-only cards.

use vellum_card::effect::build::{
    change_rule, exchange_control, modify, permanents, target, target_player, this,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, CardDef, Condition, Cost, DamageMatch, Duration, Face, Filter, Governed, Keywords,
    ManaCost, Modification, ObjectAbility, Objects, Players, Recipients, Replacement, RuleChange,
    Subtype, Subtypes, TargetKind, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::{Game, REMOVAL, cast, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const AURA: Face = FREE
    .types(Types::ENCHANTMENT)
    .subtypes(Subtypes::of(&[Subtype::Aura]));
const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);
const UNTAPPED: Condition = Condition::Is(this(), Filter::Not(&Filter::Tapped));
const KEPT: Objects = permanents(Filter::All(&[
    ARTIFACT,
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Whose(&Players::You),
]));

/// "As long as this creature is untapped, noncreature artifacts you control can't be enchanted and
/// other players can't gain control of them."
static KEEPER: CardDef = card(
    "Test Keeper",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 4)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BecomeEnchanted(KEPT),
                when: When::Never,
            })
            .only_if(&UNTAPPED),
            Ability::rule_change(&RuleChange {
                players: Players::EachOpponent,
                what: Governed::GainControl(KEPT),
                when: When::Never,
            })
            .only_if(&UNTAPPED),
        ])],
);
static IDOL: CardDef = card("Test Idol", &[FREE.types(Types::ARTIFACT)]);
static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
/// "Enchant artifact"
static CHARM: CardDef = card(
    "Test Charm",
    &[AURA.abilities(&[Ability::spell().target(&TargetSpec::permanent(ARTIFACT))])],
);
/// "Gain control of all artifacts and creatures."
static HEIST: CardDef = card(
    "Test Heist",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::ARTIFACT.union(Types::CREATURE))),
            &[Modification::Control],
            Duration::Indefinite,
        ))])],
);
/// "Exchange control of two target permanents."
static SWAP: CardDef = card(
    "Test Swap",
    &[FREE.types(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any))
        .effect(&exchange_control(target(), target()))])],
);
/// "Shroud. {0}: Until end of turn, this can be the target of spells and abilities controlled by target
/// player as though it didn't have shroud."
static SPIRIT: CardDef = card(
    "Test Spirit",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .keywords(Keywords::SHROUD)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::player())
            .effect(&change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::IgnoreShroud(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ))])],
);
/// "Enchant creature. All damage that would be dealt to enchanted creature is dealt to its controller
/// instead."
static LINK: CardDef = card(
    "Test Link",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::redirects_damage_to_its_controller(
            &DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                ..DamageMatch::ANY
            },
        )),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &KEEPER, &IDOL, &BEAR, &CHARM, &HEIST, &SWAP, &SPIRIT, &LINK, &REMOVAL,
]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (2, KEEPER.name),
    (2, IDOL.name),
    (3, BEAR.name),
    (2, CHARM.name),
    (1, HEIST.name),
    (1, SWAP.name),
    (1, SPIRIT.name),
    (2, LINK.name),
    (2, REMOVAL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn arrives(g: &mut Game, player: Seat, name: &str) -> Slot {
    g.give(player, name, Zone::Battlefield)
}

/// Chooses each of `targets` that is asked for.
fn aims(g: &mut Game, targets: &[Slot]) {
    for &target in targets {
        let d = g.current();
        if d.kind != DecisionKind::Target {
            return;
        }
        if object_index(&d, target).is_some() {
            g.pick_object(target);
        } else {
            g.pick(Opt::Object(target));
        }
    }
}

/// `player`, whose turn it becomes, casts the spell `name` at `targets`.
fn casts(g: &mut Game, player: Seat, name: &str, targets: &[Slot]) -> Slot {
    g.main(player);
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
    aims(g, targets);
    spell
}

/// The active player gives `player` the right to target the Spirit in `slot`.
fn opens(g: &mut Game, slot: Slot, player: Seat) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    g.pick(Opt::Player(player));
    g.pass_both();
}

/// Whether `player`, whose turn it becomes, may cast a "Destroy target creature" from their hand.
fn can_target_a_creature(g: &mut Game, player: Seat, removal: Slot) -> bool {
    g.main(player);
    g.offers_cast(removal)
}

/// An Aura spell can't target the artifact, and one that did has an illegal target as it resolves.
#[test]
fn an_aura_neither_targets_the_artifact_nor_resolves_onto_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let keeper = arrives(&mut g, them, KEEPER.name);
    let idol = arrives(&mut g, them, IDOL.name);
    let charm = g.give(me, CHARM.name, Zone::Hand);
    assert!(!g.offers_cast(charm));
    g.s.board().set_tapped(keeper, true);
    assert!(g.offers_cast(charm));
    g.pick(cast(charm));
    g.s.board().set_tapped(keeper, false);
    g.pass_both();
    assert_eq!(g.s.object(charm).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(idol).zone(), Zone::Battlefield);
}

/// An Aura that is attached as the ban begins stays.
#[test]
fn an_attached_aura_stays() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let keeper = arrives(&mut g, them, KEEPER.name);
    let idol = arrives(&mut g, them, IDOL.name);
    g.s.board().set_tapped(keeper, true);
    let charm = casts(&mut g, me, CHARM.name, &[idol]);
    g.pass_both();
    g.s.board().set_tapped(keeper, false);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority);
    assert_eq!(g.s.object(charm).attached_to(), Some(idol));
}

/// One effect that would take the creature and the artifact together takes only the creature, and the
/// artifact doesn't follow once the ban is over.
#[test]
fn an_effect_that_takes_the_keeper_leaves_the_artifact() {
    for tapped in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let keeper = arrives(&mut g, them, KEEPER.name);
        let idol = arrives(&mut g, them, IDOL.name);
        g.s.board().set_tapped(keeper, tapped);
        casts(&mut g, me, HEIST.name, &[]);
        g.pass_both();
        g.decide();
        assert_eq!(g.s.controller(keeper), me);
        assert_eq!(g.s.controller(idol), if tapped { me } else { them });
        g.s.board().set_tapped(keeper, true);
        g.decide();
        assert_eq!(g.s.controller(idol), if tapped { me } else { them });
    }
}

/// CR 701.12a: no part of an exchange that can't be completed happens.
#[test]
fn an_exchange_with_the_artifact_does_nothing() {
    for tapped in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let keeper = arrives(&mut g, them, KEEPER.name);
        let idol = arrives(&mut g, them, IDOL.name);
        let bear = arrives(&mut g, me, BEAR.name);
        g.s.board().set_tapped(keeper, tapped);
        casts(&mut g, me, SWAP.name, &[idol, bear]);
        g.pass_both();
        g.decide();
        let (of_idol, of_bear) = if tapped { (me, them) } else { (them, me) };
        assert_eq!(g.s.controller(idol), of_idol);
        assert_eq!(g.s.controller(bear), of_bear);
    }
}

/// Only the player chosen may target it, and a second activation adds another player.
#[test]
fn shroud_is_ignored_for_the_players_chosen() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let spirit = arrives(&mut g, me, SPIRIT.name);
    for player in [me, them] {
        for _ in 0..2 {
            arrives(&mut g, player, LAND.name);
        }
    }
    let mine = g.give(me, REMOVAL.name, Zone::Hand);
    let theirs = g.give(them, REMOVAL.name, Zone::Hand);
    assert!(!can_target_a_creature(&mut g, me, mine));
    opens(&mut g, spirit, them);
    assert!(!can_target_a_creature(&mut g, me, mine));
    assert!(can_target_a_creature(&mut g, them, theirs));
    g.main(me);
    opens(&mut g, spirit, me);
    assert!(can_target_a_creature(&mut g, me, mine));
    assert!(can_target_a_creature(&mut g, them, theirs));
}

/// The creature is dealt none of the damage and its controller all of it, once, with two Auras too.
#[test]
fn the_controller_is_dealt_the_damage() {
    for links in [1, 2] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let bear = arrives(&mut g, them, BEAR.name);
        let source = arrives(&mut g, me, BEAR.name);
        for _ in 0..links {
            casts(&mut g, me, LINK.name, &[bear]);
            g.pass_both();
        }
        let before = g.s.player(them).life();
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        let (from, to) = (g.s.object_ref(source), g.s.object_ref(bear));
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        crate::facade::combat::damage::deal(&mut game, from, Recipient::Permanent(to), 3, false)
            .unwrap();
        assert_eq!(g.s.object(bear).damage(), 0);
        assert_eq!(g.s.player(them).life(), before - 3);
    }
}
