//! "As long as the top card of your graveyard is a creature card, this creature has the full text of
//! that card and has the text ..." (`Modification::FullTextOfGraveyardTop`): a text-changing effect
//! ([CR 613.1c]): "Layer 3: Text-changing effects are applied." Shown with test cards.
//!
//! [CR 613.1c]: https://yawgatog.com/resources/magic-rules/#R6131c

use vellum_card::definition::card;
use vellum_card::effect::build::{become_copy, create_copy, gain_life, nth_target, target, you};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Colors, CopyChange, CopyException, Cost, CounterKind,
    Duration, Effect, ExceptIx, Face, Filter, GrantIx, Keywords, LayerSpec, ManaCost, Modification,
    ObjectAbility, Objects, Replacement, TargetSpec, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason, Sink};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

const BODY: Face = Face {
    types: Types::CREATURE,
    has_mana_cost: true,
    ..Face::EMPTY
};
const GAIN: Ability =
    Ability::activated(Cost::mana(ManaCost::NONE)).effect(&const { gain_life(you(), 1) });

/// A blue 0/1 with the ability, and "{0}: You gain 1 life" as the text that comes with it and as an
/// ability of its own.
static SHIFTER: CardDef = card(
    "Test Shifter",
    &[Face {
        power: Some(0),
        toughness: Some(1),
        colors: Colors::BLUE,
        excepts: &[CopyException(&[CopyChange::Has(GrantIx::new(0))])],
        grants: &[GAIN],
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::FullTextOfGraveyardTop {
                    card: &Filter::Types(Types::CREATURE),
                    with: ExceptIx::new(0),
                }],
            }),
            GAIN,
        ],
        ..BODY
    }],
);
/// A green 4/4 flier with "When this creature enters, you gain 5 life" that enters with two +1/+1
/// counters.
static BEAST: CardDef = card(
    "Test Beast",
    &[Face {
        power: Some(4),
        toughness: Some(4),
        colors: Colors::GREEN,
        keywords: Keywords::FLYING,
        abilities: &[
            Ability::triggered(&Trigger::ENTERS).effect(&const { gain_life(you(), 5) }),
            Ability::replacing(
                &const { Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::Fixed(2)) },
            ),
        ],
        ..BODY
    }],
);
/// A 1/1 with "You may have this creature enter as a copy of any creature on the battlefield."
static CLONE: CardDef = card(
    "Test Clone",
    &[Face {
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::replacing(
            &const { Replacement::enter_as_copy(&Filter::Types(Types::CREATURE), None) },
        )],
        ..BODY
    }],
);
/// "{0}: Create a token that's a copy of target creature", "{0}: Gain control of target creature",
/// "{0}: Target creature becomes a copy of target creature until end of turn" and "{0}: Target
/// creature loses all abilities until end of turn".
static DEVICE: CardDef = card(
    "Test Device",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::mana(ManaCost::NONE))
                .target(&TargetSpec::creature())
                .effect(&const { create_copy(you(), target()) }),
            Ability::activated(Cost::mana(ManaCost::NONE))
                .target(&TargetSpec::creature())
                .effect(&Effect::Modify {
                    objects: target(),
                    modifications: &[Modification::Control],
                    duration: Duration::Indefinite,
                }),
            Ability::activated(Cost::mana(ManaCost::NONE))
                .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
                .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::EndOfTurn) }),
            Ability::activated(Cost::mana(ManaCost::NONE))
                .target(&TargetSpec::creature())
                .effect(&Effect::Modify {
                    objects: target(),
                    modifications: &[Modification::LoseAllAbilities],
                    duration: Duration::EndOfTurn,
                }),
        ],
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &SHIFTER, &BEAST, &CLONE, &DEVICE]);
    Game::with(
        &CARDS,
        &[
            (28, LAND.name),
            (4, SHIFTER.name),
            (4, BEAST.name),
            (3, CLONE.name),
            (1, DEVICE.name),
        ],
        Profile::EXACT,
    )
}

fn settle(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    if let Err(violation) = g.s.check_invariants(&g.t) {
        panic!("{violation:?}");
    }
}

fn put(g: &mut Game, slot: Slot, zone: Zone) {
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(slot),
        zone,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
    settle(g);
}

/// Takes a card out of a graveyard as no event.
fn remove(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
        .unwrap();
    settle(g);
}

fn activate(g: &mut Game, slot: Slot, ability: u8, targets: &[Slot]) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(ability)),
    });
    for &at in targets {
        let d = g.current();
        // The only legal target is chosen without asking.
        if d.kind != DecisionKind::Priority {
            g.choose(object_index(&d, at).expect("a target offered"));
        }
    }
    g.pass_both();
    settle(g);
}

fn is(g: &Game, slot: Slot, def: &CardDef, pt: (i64, i64)) {
    assert_eq!(g.s.permanent_name(&g.t, slot), def.name);
    let (power, toughness) = (g.s.power(&g.t, slot), g.s.toughness(&g.t, slot));
    assert_eq!((i64::from(power), i64::from(toughness)), pt);
}

fn has_own_text(g: &Game, slot: Slot) {
    is(g, slot, &SHIFTER, (0, 1));
    assert_eq!(g.s.colors(&g.t, slot), Colors::BLUE);
    assert!(!g.s.keywords(&g.t, slot).contains(Keywords::FLYING));
}

/// It changes at once, in both directions, and only for the very top card of its controller's
/// graveyard. It does not enter again, so it gets no counters and triggers nothing.
#[test]
fn it_has_the_text_of_the_very_top_card_while_that_is_a_creature_card() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    settle(&mut g);
    has_own_text(&g, shifter);
    g.give(them, BEAST.name, Zone::Graveyard);
    settle(&mut g);
    has_own_text(&g, shifter);

    let beast = g.give(me, BEAST.name, Zone::Graveyard);
    settle(&mut g);
    is(&g, shifter, &BEAST, (4, 4));
    assert_eq!(g.s.colors(&g.t, shifter), Colors::GREEN);
    assert!(g.s.keywords(&g.t, shifter).contains(Keywords::FLYING));
    assert!(g.s.triggers().is_empty());

    let land = g.give(me, LAND.name, Zone::Graveyard);
    settle(&mut g);
    has_own_text(&g, shifter);
    remove(&mut g, land);
    is(&g, shifter, &BEAST, (4, 4));
    remove(&mut g, beast);
    has_own_text(&g, shifter);
    assert!(g.s.triggers().is_empty());
}

/// Two of them at once, one of which dies: the other then has the text of a Shifter, which is what it
/// says itself, and the one in the graveyard is its own card.
#[test]
fn one_that_dies_gives_the_other_its_printed_text() {
    let mut g = game();
    let me = g.me;
    let first = g.give(me, SHIFTER.name, Zone::Battlefield);
    let second = g.give(me, SHIFTER.name, Zone::Battlefield);
    g.give(me, BEAST.name, Zone::Graveyard);
    settle(&mut g);
    is(&g, first, &BEAST, (4, 4));
    is(&g, second, &BEAST, (4, 4));
    put(&mut g, first, Zone::Graveyard);
    has_own_text(&g, second);
    assert_eq!(g.s.definition_name(&g.t, first), SHIFTER.name);
}

/// "When this creature enters" and "enters with" of the text it has as it enters apply (see CR
/// 603.6a and CR 614.12), though they do nothing for one already on the battlefield.
#[test]
fn it_enters_with_the_text_it_will_have() {
    let mut g = game();
    let me = g.me;
    g.give(me, BEAST.name, Zone::Graveyard);
    let shifter = g.give(me, SHIFTER.name, Zone::Hand);
    g.main(me);
    settle(&mut g);
    put(&mut g, shifter, Zone::Battlefield);
    is(&g, shifter, &BEAST, (6, 6));
    assert_eq!(g.s.triggers().len(), 1);
}

/// It looks at the graveyard of the player who controls it now.
#[test]
fn one_that_changes_control_looks_at_its_new_controllers_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shifter = g.give(them, SHIFTER.name, Zone::Battlefield);
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    g.give(me, BEAST.name, Zone::Graveyard);
    g.main(me);
    settle(&mut g);
    has_own_text(&g, shifter);
    activate(&mut g, device, 1, &[shifter]);
    assert_eq!(g.s.controller(shifter), me);
    is(&g, shifter, &BEAST, (4, 4));
}

/// A copy has the printed text, not the text its original has now, and looks at its own controller's
/// graveyard (see CR 707.2).
#[test]
fn a_copy_has_the_printed_text() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shifter = g.give(them, SHIFTER.name, Zone::Battlefield);
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    g.give(them, BEAST.name, Zone::Graveyard);
    g.main(me);
    settle(&mut g);
    is(&g, shifter, &BEAST, (4, 4));
    let before = g.s.in_zone(Zone::Battlefield);
    activate(&mut g, device, 0, &[shifter]);
    let token = (g.s.in_zone(Zone::Battlefield) & !before)
        .min(|slot| slot)
        .expect("a token");
    has_own_text(&g, token);
    let beast = g.give(me, BEAST.name, Zone::Graveyard);
    settle(&mut g);
    is(&g, token, &BEAST, (4, 4));
    remove(&mut g, beast);
    has_own_text(&g, token);
}

/// A permanent that enters as a copy of one is such a creature too.
#[test]
fn a_clone_of_it_enters_with_the_printed_text() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shifter = g.give(them, SHIFTER.name, Zone::Battlefield);
    g.give(them, BEAST.name, Zone::Graveyard);
    let clone = g.give(me, CLONE.name, Zone::Hand);
    g.main(me);
    settle(&mut g);
    is(&g, shifter, &BEAST, (4, 4));
    g.pick(cast(clone));
    g.pass_both();
    g.pick(Opt::Object(shifter));
    let _ = g.current();
    settle(&mut g);
    has_own_text(&g, clone);
}

/// A copy effect on it applies first, in layer 1, whenever it began (see CR 613.1a). What it becomes
/// has no such ability, and it has the text again once that effect ends.
#[test]
fn becoming_a_copy_takes_the_ability_away() {
    let mut g = game();
    let me = g.me;
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    let clone = g.give(me, CLONE.name, Zone::Battlefield);
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    g.s.board()
        .set_counters(clone, CounterKind::PlusOne, 1)
        .unwrap();
    g.give(me, BEAST.name, Zone::Graveyard);
    g.main(me);
    settle(&mut g);
    is(&g, shifter, &BEAST, (4, 4));
    activate(&mut g, device, 2, &[shifter, clone]);
    is(&g, shifter, &CLONE, (1, 1));
    // The other way round: a copy of it has the ability, and so the text.
    let other = g.give(me, SHIFTER.name, Zone::Battlefield);
    settle(&mut g);
    activate(&mut g, device, 2, &[clone, other]);
    is(&g, clone, &BEAST, (5, 5));
    g.main(g.them);
    g.at(g.them, crate::facade::state::TurnStep::End);
    crate::facade::turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    settle(&mut g);
    is(&g, shifter, &BEAST, (4, 4));
    is(&g, clone, &CLONE, (2, 2));
}

/// An effect that removes its abilities applies in layer 6, after this one (see CR 613.6): it keeps
/// the name, the size and the color of the card, and has none of its abilities, nor its own.
#[test]
fn losing_all_abilities_leaves_the_rest_of_the_text() {
    let mut g = game();
    let me = g.me;
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    g.give(me, BEAST.name, Zone::Graveyard);
    g.main(me);
    settle(&mut g);
    activate(&mut g, device, 3, &[shifter]);
    is(&g, shifter, &BEAST, (4, 4));
    assert!(!g.s.keywords(&g.t, shifter).contains(Keywords::FLYING));
    assert!(g.s.abilities_may_be_lost());
    for ability in [0, 1] {
        assert!(!g.s.has_ability(shifter, AbilityIx::new(ability)));
    }
}

/// Its counters and its owner stay as its text changes, and it goes to its owner's graveyard as the
/// card it is.
#[test]
fn it_is_its_own_card_wherever_it_goes() {
    let mut g = game();
    let me: Seat = g.me;
    let shifter = g.give(me, SHIFTER.name, Zone::Battlefield);
    g.s.board()
        .set_counters(shifter, CounterKind::PlusOne, 1)
        .unwrap();
    g.give(me, BEAST.name, Zone::Graveyard);
    settle(&mut g);
    is(&g, shifter, &BEAST, (5, 5));
    put(&mut g, shifter, Zone::Hand);
    assert_eq!(g.s.definition_name(&g.t, shifter), SHIFTER.name);
}
