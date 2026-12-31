//! Life added to what a spell costs for what it targets ([`SpellCost::Life`]), with test-only
//! cards: which targets, modes and payments are offered where the caster's life can't pay all of
//! it (see CR 119.4), and what is paid (see CR 601.2f).

use vellum_card::effect::build::{cast_if_able_free, destroy, draw, hand_of, target, you};
use vellum_card::prelude::targets_this;
use vellum_card::{
    CostPart, Governed, ManaColor, Modal, Mode, Players, RuleChange, SpellCost, TargetKind,
    TargetSpec, When, mana,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Cost, Face, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, Profile};

/// "Spells your opponents cast that target this creature cost an additional 3 life to cast."
static LIFE: RuleChange =
    RuleChange::spell_costs(Players::EachOpponent, targets_this(), SpellCost::Life(3));

static TERROR: CardDef = vellum_card::card(
    "Test Terror",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(5, 4)
        .abilities(&[Ability::rule_change(&LIFE)])],
);

const DESTROY: Mode = Mode::new(&destroy(target()), &[TargetSpec::creature()]);
const DRAW: Mode = Mode::new(&draw(you(), 1), &[]);

/// {1}: "Choose one: destroy target creature; or draw a card."
static CHARM: CardDef = vellum_card::card(
    "Test Charm",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(&Modal::choose_one(&[DESTROY, DRAW]))])],
);

/// {B/P}{B/P}: "Destroy target creature."
static RENDER: CardDef = vellum_card::card(
    "Test Render",
    &[Face::EMPTY
        .cost(mana("{B/P}{B/P}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);

/// "As an additional cost to cast this spell, pay 2 life or pay {2}. Destroy target creature."
static BARGAIN: CardDef = vellum_card::card(
    "Test Bargain",
    &[Face {
        additional_cost: &[CostPart::OneOf(&[
            Cost::of_parts(&[CostPart::Life(2)]),
            Cost::mana(mana("{2}")),
        ])],
        ..Face::EMPTY
            .cost(mana("{1}"))
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&destroy(target()))])
    }],
);

/// {1}: "Destroy up to two target creatures."
static VOLLEY: CardDef = vellum_card::card(
    "Test Volley",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&destroy(target()))])],
);

/// {B}{B}: "Destroy target creature."
static SMITE: CardDef = vellum_card::card(
    "Test Smite",
    &[Face::EMPTY
        .cost(mana("{B}{B}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);

/// "For each {B} in a cost, you may pay 2 life rather than pay that mana."
static LIFE_FOR_BLACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LifeForMana(ManaColor::Black),
    when: When::AsUsual,
};

static PACT: CardDef = vellum_card::card(
    "Test Pact",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&LIFE_FOR_BLACK)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &TERROR, &CHARM, &RENDER, &BARGAIN, &VOLLEY, &SMITE, &PACT,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Terror"),
    (1, "Test Charm"),
    (1, "Test Render"),
    (1, "Test Bargain"),
    (1, "Test Volley"),
    (1, "Test Smite"),
    (1, "Test Pact"),
];

/// My `life` life and `lands` lands against the opponent's Terror, with `spell` in my hand.
fn game(life: i16, lands: usize, spell: &str) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.s.board().set_life(g.me, life);
    g.give(g.them, "Test Terror", Zone::Battlefield);
    for _ in 0..lands {
        g.give(g.me, "Test Land", Zone::Battlefield);
    }
    let spell = g.give(g.me, spell, Zone::Hand);
    (g, spell)
}

/// The numbers the open question offers: modes, Phyrexian symbols or alternatives.
fn offered(g: &mut Game) -> Vec<u8> {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Mode, "{d:?}");
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

/// A mode whose only target costs more life than its caster has can't be chosen: with 2 life the
/// Charm draws a card.
#[test]
fn a_mode_with_no_target_its_caster_can_pay_for_is_not_offered() {
    let (mut g, charm) = game(2, 1, "Test Charm");
    assert!(g.offers_cast(charm));
    g.pick(cast(charm));
    // One mode is left, so nothing asks.
    assert!(!g.s.spell_modes(charm).iter().any(|mode| mode.get() == 0));
    assert_eq!(g.s.player(g.me).life(), 2);

    let (mut g, charm) = game(3, 1, "Test Charm");
    g.pick(cast(charm));
    assert_eq!(offered(&mut g), [0, 1]);
    g.pick(Opt::Number(0));
    assert_eq!(g.s.player(g.me).life(), 0);
}

/// The life for Phyrexian symbols and the life for the target come from one life total: a Render
/// with no land costs 4 and 3.
#[test]
fn phyrexian_symbols_leave_the_life_for_the_target() {
    let (mut g, render) = game(6, 0, "Test Render");
    assert!(!g.offers_cast(render), "4 and 3 life are more than 6");
    let (mut g, render) = game(7, 0, "Test Render");
    assert!(g.offers_cast(render));
    g.pick(cast(render));
    assert_eq!(g.s.object(render).zone(), Zone::Stack);
    assert_eq!(g.s.player(g.me).life(), 0);
}

/// An additional cost paid with life leaves the life for the target too: at 4 life the {2} is
/// the one alternative left, and with one land the spell can't be cast at all.
#[test]
fn an_alternative_that_takes_life_leaves_the_life_for_the_target() {
    let (mut g, bargain) = game(4, 1, "Test Bargain");
    assert!(!g.offers_cast(bargain), "3 and 2 life are more than 4");
    let (mut g, bargain) = game(4, 3, "Test Bargain");
    assert!(g.offers_cast(bargain));
    g.pick(cast(bargain));
    assert_eq!(g.s.player(g.me).life(), 1);
    let (mut g, bargain) = game(5, 3, "Test Bargain");
    g.pick(cast(bargain));
    assert_eq!(offered(&mut g), [0, 1]);
    g.pick(Opt::Number(0));
    assert_eq!(g.s.player(g.me).life(), 0);
}

/// Two Terrors cost 6 life together, so a player with 5 may target one of them and never announces
/// two targets.
#[test]
fn a_number_of_targets_too_dear_together_is_not_offered() {
    for (life, most) in [(2, 0), (5, 1), (6, 2)] {
        let (mut g, volley) = game(life, 1, "Test Volley");
        g.give(g.them, "Test Terror", Zone::Battlefield);
        g.pick(cast(volley));
        let d = g.current();
        if most == 0 {
            assert_ne!(d.kind, DecisionKind::Target, "{d:?}");
            assert_eq!(g.s.player(g.me).life(), life);
            continue;
        }
        assert_eq!(d.kind, DecisionKind::TargetCount, "{d:?}");
        assert_eq!(d.len(), most + 1, "at {life} life: {d:?}");
        g.pick(Opt::Number(u8::try_from(most).unwrap()));
        assert_eq!(
            g.s.player(g.me).life(),
            life - 3 * i16::try_from(most).unwrap()
        );
    }
}

/// The life for a color's symbols and the life for the target come from one life total: a Smite
/// with no black mana costs 4 and 3.
#[test]
fn symbols_of_a_color_paid_with_life_leave_the_life_for_the_target() {
    let (mut g, smite) = game(6, 0, "Test Smite");
    g.give(g.me, "Test Pact", Zone::Battlefield);
    assert!(!g.offers_cast(smite));

    let (mut g, smite) = game(7, 0, "Test Smite");
    g.give(g.me, "Test Pact", Zone::Battlefield);
    assert!(g.offers_cast(smite));
    g.pick(cast(smite));
    assert_eq!(g.s.player(g.me).life(), 0);
}

/// "This spell costs 3 life more to cast for each target. Destroy any number of target
/// creatures."
static PURGE: CardDef = vellum_card::card(
    "Test Purge",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::INSTANT)
        .abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::LifePerTarget(3),
            ))
            .on_the_stack(),
            Ability::spell()
                .target(&TargetSpec {
                    count: u8::MAX,
                    optional: true,
                    ..TargetSpec::creature()
                })
                .effect(&destroy(target())),
        ])],
);

/// "{0}: You cast a card from your hand without paying its mana cost if able."
static EVOKER: CardDef = vellum_card::card(
    "Test Evoker",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE)
            .effect(&cast_if_able_free(you(), hand_of(&Players::You)))],
        ..Face::EMPTY
    }],
);

static PURGE_CARDS: CardTable = CardTable::new(&[&LAND, &TERROR, &PURGE, &EVOKER]);
const PURGE_DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Terror"),
    (1, "Test Purge"),
    (1, "Test Evoker"),
];

/// My `life` life, two Terrors of mine (whose own life is asked of opponents alone), a land, and
/// a Purge in hand.
fn purging(life: i16, profile: Profile) -> (Game, Slot) {
    let mut g = Game::with(&PURGE_CARDS, PURGE_DECK, profile);
    g.s.board().set_life(g.me, life);
    g.give(g.me, "Test Terror", Zone::Battlefield);
    g.give(g.me, "Test Terror", Zone::Battlefield);
    g.give(g.me, "Test Land", Zone::Battlefield);
    let purge = g.give(g.me, "Test Purge", Zone::Hand);
    (g, purge)
}

/// The numbers of targets the open question offers.
fn counts(g: &mut Game) -> usize {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount, "{d:?}");
    d.len()
}

/// Only as many targets as their caster has the life for are offered, the life is paid for each
/// one chosen, and an agent that plays by itself keeps its last life.
#[test]
fn a_spell_is_cast_at_no_more_targets_than_its_life_pays_for() {
    let greedy = Profile {
        payment: Payment::Greedy,
        ..Profile::EXACT
    };
    for (profile, life, most) in [
        (Profile::EXACT, 5, 1_u8),
        (Profile::EXACT, 6, 2),
        (greedy, 6, 1),
    ] {
        let (mut g, purge) = purging(life, profile);
        g.pick(cast(purge));
        assert_eq!(counts(&mut g), usize::from(most) + 1, "at {life} life");
    }
    for chosen in [0, 1] {
        let (mut g, purge) = purging(5, Profile::EXACT);
        g.pick(cast(purge));
        g.pick(Opt::Number(chosen));
        // One of the two creatures.
        if chosen > 0 {
            let d = g.current();
            g.choose(Choice(0));
            assert_eq!(d.kind, DecisionKind::Target, "{d:?}");
        }
        assert_eq!(g.s.object(purge).zone(), Zone::Stack);
        assert_eq!(g.s.player(g.me).life(), 5 - 3 * i16::from(chosen));
    }
}

/// A spell cast without paying its mana cost still costs the life (see CR 118.9d).
#[test]
fn a_spell_cast_free_still_takes_life_for_each_target() {
    let (mut g, _purge) = purging(5, Profile::EXACT);
    let evoker = g.give(g.me, "Test Evoker", Zone::Battlefield);
    let ability = vellum_card::ObjectAbility::own(0);
    g.pick(Opt::Activate {
        slot: evoker,
        ability,
    });
    g.pass_both();
    assert_eq!(counts(&mut g), 2);
    g.pick(Opt::Number(1));
    g.decide();
    g.choose(Choice(0));
    assert_eq!(g.s.player(g.me).life(), 2);
}
