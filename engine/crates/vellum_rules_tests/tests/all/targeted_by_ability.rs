//! "Counter target artifact spell you control that isn't the target of an ability from another
//! creature named Test Artisans" ([`Filter::TargetedByAbilityOf`]), with test-only cards (see
//! CR 602.2b and CR 608.2b). The target is chosen before the coin is flipped.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::chance::{Chance, Random};
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Scratch};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

const ANOTHER_ARTISANS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Named("Test Artisans"),
    Filter::Not(&Filter::OneOf(&Objects::This)),
]);

static ARTISANS: CardDef = card(
    "Test Artisans",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 3)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::TargetedByAbilityOf(&ANOTHER_ARTISANS)),
                ]),
            ))
            .effect(&sequence(&[
                flip_coin(you()),
                if_else(if_you_win_the_flip(), &draw(you(), 1), &counter(target())),
            ]))])],
);
static TRINKET: CardDef = card("Test Trinket", &[FREE.types(Types::ARTIFACT)]);
static KILL: CardDef = card(
    "Test Kill",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);
static DENY: CardDef = card(
    "Test Deny",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
        .effect(&counter(target()))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &ARTISANS, &TRINKET, &KILL, &DENY]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, ARTISANS.name),
    (2, TRINKET.name),
    (1, KILL.name),
    (1, DENY.name),
];

const ACTIVATE: ObjectAbility = ObjectAbility::own(0);

/// Two Artisans and an artifact spell on the stack, with the next coin lost or won.
fn setup(won: bool) -> (Game, [Slot; 2], Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.x = Scratch::recording();
    let mut chance = Chance::default();
    chance.replay([Random::Flip { player: me, won }]);
    g.x.events.set_chance(Some(chance));
    let artisans = [(); 2].map(|()| g.give(me, ARTISANS.name, Zone::Battlefield));
    // Identical creatures are offered as one, so the two differ.
    g.s.board().set_damage(artisans[1], 1);
    let trinket = g.give(me, TRINKET.name, Zone::Hand);
    g.pick(cast(trinket));
    (g, artisans, trinket)
}

fn activation(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ACTIVATE,
    }
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, activation(slot)).is_some()
}

fn hand(g: &Game) -> u32 {
    g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count()
}

/// Casts `name` and chooses `target` for it, if there is a choice.
fn cast_at(g: &mut Game, name: &str, target: Slot) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(target);
    }
}

#[test]
fn a_second_artisans_cant_target_the_same_spell() {
    let (mut g, [first, second], _) = setup(false);
    assert!(offers(&mut g, second));
    g.pick(activation(first));
    assert!(!offers(&mut g, second));
}

#[test]
fn the_same_artisans_may_target_it_again_once_untapped() {
    let (mut g, [first, second], _) = setup(false);
    g.pick(activation(first));
    g.s.board().set_tapped(first, false);
    assert!(offers(&mut g, first));
    g.pick(activation(first));
    assert_eq!(g.s.stack().len(), 3);
    assert!(!offers(&mut g, second));
}

/// The source of the ability is read as it last existed (see CR 608.2h). The departed one's own
/// ability is not from "another" creature, so it still resolves.
#[test]
fn an_artisans_that_has_left_still_counts_for_its_ability() {
    let (mut g, [first, second], trinket) = setup(false);
    g.pick(activation(first));
    cast_at(&mut g, KILL.name, first);
    g.pass_both();
    assert_eq!(g.s.object(first).zone(), Zone::Graveyard);
    assert!(!offers(&mut g, second));
    g.pass_both();
    assert_eq!(g.s.object(trinket).zone(), Zone::Graveyard);
}

#[test]
fn the_flip_decides_between_a_card_and_the_counter() {
    for won in [false, true] {
        let (mut g, [first, _], trinket) = setup(won);
        g.pick(activation(first));
        let before = hand(&g);
        g.pass_both();
        assert_eq!(hand(&g), before + u32::from(won));
        let zone = if won { Zone::Stack } else { Zone::Graveyard };
        assert_eq!(g.s.object(trinket).zone(), zone);
    }
}

/// With its one target gone, the ability does nothing: no coin is flipped (see CR 608.2b).
#[test]
fn an_illegal_target_on_resolution_stops_the_flip() {
    let (mut g, [first, _], trinket) = setup(true);
    g.pick(activation(first));
    cast_at(&mut g, DENY.name, trinket);
    g.pass_both();
    assert_eq!(g.s.object(trinket).zone(), Zone::Graveyard);
    let before = hand(&g);
    g.pass_both();
    assert_eq!(hand(&g), before);
}

#[test]
fn it_cant_be_activated_without_an_artifact_spell() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let artisans = g.give(me, ARTISANS.name, Zone::Battlefield);
    assert!(!offers(&mut g, artisans));
    let kill = g.give(me, KILL.name, Zone::Hand);
    g.pick(cast(kill));
    assert!(!offers(&mut g, artisans), "an instant is no artifact spell");
}
