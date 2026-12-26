//! A rule change that stops every activated ability, mana abilities among them, of the sources
//! with a chosen name, as "Activated abilities of sources with the chosen name can't be
//! activated." does: what a player can pay with, wherever the source is, and what they are
//! offered at priority.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    AbilitySources, ChosenKind, Filter, Governed, Named, Players, Replacement, RuleChange, When,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::memos::Memo;

use super::LAND;
use super::cast::{Game, cast};
use super::hand_mana::GUIDE;
use crate::facade::card::{
    Ability, CardDef, Cost, CostAction, CostPart, Face, ManaColor, ManaSet, Types,
};
use crate::facade::ids::{Seat, Slot};
use crate::facade::reference::check_references;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, PlayerSet, Profile};

const fn prohibits(sources: AbilitySources, mana_abilities: bool) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::ActivateAbilities {
            sources,
            mana_abilities,
        },
        when: When::Never,
    }
}

/// "As this artifact enters, choose a card name. Activated abilities of sources with the chosen
/// name can't be activated."
static REVOKER: CardDef = vellum_card::definition::card(
    "Test Revoker",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::rule_change(&prohibits(AbilitySources::Named(Named::Chosen), true)),
    ])],
);

/// The same with "unless they're mana abilities".
static NEEDLE: CardDef = vellum_card::definition::card(
    "Test Needle",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::rule_change(&prohibits(AbilitySources::Named(Named::Chosen), false)),
    ])],
);

/// "Activated abilities of artifacts can't be activated."
static SILENCE: CardDef = vellum_card::definition::card(
    "Test Silence",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&prohibits(
            AbilitySources::Matching(Filter::Types(Types::ARTIFACT)),
            true,
        ))])],
);

/// "{T}: Add {R}." and "{T}: You gain 1 life.", an artifact.
static MOX: CardDef = vellum_card::definition::card(
    "Test Mox",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
    ])],
);

/// "{T}: Add {R}.", an enchantment.
static SHRINE: CardDef = vellum_card::definition::card(
    "Test Shrine",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);

/// "{1}, Exile this card from your graveyard: Add one mana of any color.", an artifact.
static LANTERN: CardDef = vellum_card::definition::card(
    "Test Lantern",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(
                vellum_card::mana("{1}"),
                &[CostPart::This(CostAction::Exile)],
            ),
            ManaSet::any_color(1),
        )
        .in_graveyard()])],
);

static RED: CardDef = vellum_card::definition::card(
    "Test Red",
    &[Face::EMPTY
        .cost(vellum_card::mana("{R}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &REVOKER, &NEEDLE, &SILENCE, &MOX, &SHRINE, &GUIDE, &LANTERN, &RED,
]);

/// A game whose player taps mana ahead, so that priority offers mana abilities.
fn game() -> Game {
    let deck = &[
        (20, LAND.name),
        (3, REVOKER.name),
        (3, NEEDLE.name),
        (2, SILENCE.name),
        (3, MOX.name),
        (3, SHRINE.name),
        (2, GUIDE.name),
        (2, LANTERN.name),
        (2, RED.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::of([g.me]),
        ..Profile::EXACT
    });
    g
}

/// Brings the layers up to date after the test changed the board directly, and checks the mana
/// solver's answers against the brute force.
fn check(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    check_references(&g.s, &g.t).unwrap();
}

/// Puts `lock` onto `player`'s battlefield with the name of `named` chosen.
fn choosing(g: &mut Game, player: Seat, lock: &CardDef, named: &'static CardDef) -> Slot {
    let slot = g.give(player, lock.name, Zone::Battlefield);
    let name = ChosenValue::Name(Some(g.t.index_of(named).unwrap()));
    g.s.board().remember(slot, Memo::Chosen(name)).unwrap();
    check(g);
    slot
}

/// [`choosing`] for the other player.
fn they_choose(g: &mut Game, lock: &CardDef, named: &'static CardDef) -> Slot {
    choosing(g, g.them, lock, named)
}

/// How many abilities of the object in `slot` priority offers, mana abilities included.
fn offered(g: &mut Game, slot: Slot) -> usize {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    (0..d.len())
        .filter(|&i| {
            matches!(
                d.candidates.option(Choice::at(i)),
                Some(Opt::Activate { slot: s, .. } | Opt::Mana { slot: s, .. }) if s == slot
            )
        })
        .count()
}

/// Whichever player's permanent makes it, the ban stops both abilities of each permanent with the
/// name and leaves those of others, until the permanent that makes it leaves.
#[test]
fn both_abilities_of_a_named_permanent_stop_for_each_player() {
    for mine in [true, false] {
        let mut g = game();
        let mox = g.give(g.me, MOX.name, Zone::Battlefield);
        let red = g.give(g.me, RED.name, Zone::Hand);
        g.give(g.me, LAND.name, Zone::Hand);
        check(&mut g);
        assert_eq!((offered(&mut g, mox), g.offers_cast(red)), (2, true));
        let holder = if mine { g.me } else { g.them };
        let revoker = choosing(&mut g, holder, &REVOKER, &MOX);
        assert_eq!((offered(&mut g, mox), g.offers_cast(red)), (0, false));
        let second = g.give(g.me, MOX.name, Zone::Battlefield);
        check(&mut g);
        assert_eq!((offered(&mut g, second), g.offers_cast(red)), (0, false));
        let shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
        check(&mut g);
        assert_eq!((offered(&mut g, shrine), g.offers_cast(red)), (1, true));
        g.s.move_object(&mut Sink::off(), shrine, Zone::Graveyard, Place::Top)
            .unwrap();
        g.s.move_object(&mut Sink::off(), revoker, Zone::Graveyard, Place::Top)
            .unwrap();
        check(&mut g);
        // The two copies are interchangeable, so one of them is offered.
        assert_eq!(offered(&mut g, mox) + offered(&mut g, second), 2);
        assert!(g.offers_cast(red));
    }
}

/// The ban with "unless they're mana abilities" beside one without: each reads its own name.
#[test]
fn a_ban_that_leaves_mana_abilities_keeps_its_own_name() {
    let mut g = game();
    let mox = g.give(g.me, MOX.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);
    they_choose(&mut g, &REVOKER, &SHRINE);
    they_choose(&mut g, &NEEDLE, &MOX);
    assert_eq!((offered(&mut g, mox), g.offers_cast(red)), (1, true));
    they_choose(&mut g, &REVOKER, &MOX);
    assert_eq!((offered(&mut g, mox), g.offers_cast(red)), (0, false));
}

/// A ban on a card type and one on a name add up.
#[test]
fn a_ban_on_a_type_and_one_on_a_name_both_stop_mana() {
    let mut g = game();
    g.give(g.me, MOX.name, Zone::Battlefield);
    g.give(g.me, SHRINE.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);
    g.give(g.them, SILENCE.name, Zone::Battlefield);
    check(&mut g);
    assert!(g.offers_cast(red), "the enchantment still makes mana");
    they_choose(&mut g, &REVOKER, &SHRINE);
    assert!(!g.offers_cast(red));
}

/// "Sources with the chosen name" are cards in a hand too.
#[test]
fn a_named_card_in_hand_makes_no_mana() {
    let mut g = game();
    let guide = g.give(g.me, GUIDE.name, Zone::Hand);
    let red = g.give(g.me, RED.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);
    they_choose(&mut g, &REVOKER, &MOX);
    assert_eq!((offered(&mut g, guide), g.offers_cast(red)), (1, true));
    they_choose(&mut g, &REVOKER, &GUIDE);
    assert_eq!((offered(&mut g, guide), g.offers_cast(red)), (0, false));
}

/// So are cards in a graveyard, while a ban on artifacts reaches permanents alone (see CR 109.2).
#[test]
fn a_named_card_in_a_graveyard_makes_no_mana() {
    let mut g = game();
    let lantern = g.give(g.me, LANTERN.name, Zone::Graveyard);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);
    g.give(g.them, SILENCE.name, Zone::Battlefield);
    they_choose(&mut g, &REVOKER, &MOX);
    assert_eq!((offered(&mut g, lantern), g.offers_cast(red)), (1, true));
    they_choose(&mut g, &REVOKER, &LANTERN);
    assert_eq!((offered(&mut g, lantern), g.offers_cast(red)), (0, false));
}

/// A mana source that isn't named pays for a spell cast while the ban is in force.
#[test]
fn an_unnamed_source_pays_in_place_of_a_named_one() {
    let mut g = game();
    let mox = g.give(g.me, MOX.name, Zone::Battlefield);
    let shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Hand);
    they_choose(&mut g, &REVOKER, &MOX);
    g.pick(cast(red));
    assert!(g.s.object(shrine).is_tapped());
    assert!(!g.s.object(mox).is_tapped());
}
