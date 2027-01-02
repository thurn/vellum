//! Rebound that a permanent gives the instant and sorcery spells its controller controls
//! ([CR 702.88a]), asked as each finishes resolving.
//!
//! [CR 702.88a]: https://yawgatog.com/resources/magic-rules/#R70288a

use vellum_card::definition::Shape;
use vellum_card::prelude::*;
use vellum_card::{
    CardDef, CastingOption, Castings, FaceIx, ManaCost, Purpose, Replaced, StackEffect,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, game};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);
static ENCHANTMENTS: Filter = Filter::Types(Types::ENCHANTMENT);

/// "Instant and sorcery spells you control have rebound."
static GIVER: CardDef = card(
    "Test Rebound Giver",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have_rebound(
            instant_or_sorcery(),
        ))])],
);

/// "You gain 2 life."
static GAIN: CardDef = card(
    "Test Given Gain",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 2))])],
);

/// "You gain 2 life. Rebound"
static PRINTED: CardDef = card(
    "Test Printed Rebound",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell().effect(&gain_life(you(), 2)),
        Ability::rebound(),
    ])],
);

/// "You gain 2 life. You may cast this card from your graveyard."
static BURIED: CardDef = card(
    "Test Given Buried",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell().effect(&gain_life(you(), 2)),
        Ability::cast_self_from(Zone::Graveyard),
    ])],
);

/// "Destroy all enchantments."
static WIPE: CardDef = card(
    "Test Given Wipe",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&destroy(permanents(ENCHANTMENTS)))])],
);

/// "Put this card into your hand."
static RETURNS: CardDef = card(
    "Test Given Returns",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&return_to_hand(this()))])],
);

/// "Copy target spell."
static COPIES: CardDef = card(
    "Test Given Copies",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell(target()))])],
);

/// "You gain 2 life. Buyback {0}"
static BUYBACK: CardDef = card(
    "Test Rebound Buyback",
    &[Face {
        casting: &[CastingOption::Buyback(ManaCost::NONE)],
        ..FREE
            .types(Types::INSTANT)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 2))])
    }],
);

/// "If a card would be put into a graveyard from anywhere, exile it instead."
static LEYLINE: CardDef = card(
    "Test Rebound Leyline",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement {
            replaces: Replaced::PutInto(&Filter::Any, Zone::Graveyard),
            rewrite: Rewrite::ToZone(Zone::Exile),
        })])],
);

/// A creature with an instant Adventure that gains 2 life.
static ADVENTURE: CardDef = card_with_shape(
    "Test Rebound Adventurer",
    Shape::Adventure,
    &[
        Face {
            power: Some(2),
            toughness: Some(2),
            ..FREE
                .types(Types::CREATURE)
                .for_shape(Shape::Adventure, FaceIx::FRONT)
        },
        FREE.named("Test Rebound Errand")
            .types(Types::INSTANT)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 2))])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

/// A creature with an instant Omen that gains 2 life.
static OMEN: CardDef = card_with_shape(
    "Test Rebound Omen Beast",
    Shape::Omen,
    &[
        Face {
            power: Some(2),
            toughness: Some(2),
            ..FREE
                .types(Types::CREATURE)
                .for_shape(Shape::Omen, FaceIx::FRONT)
        },
        FREE.named("Test Rebound Omen")
            .types(Types::INSTANT)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 2))])
            .for_shape(Shape::Omen, FaceIx::BACK),
    ],
);

/// "Whenever you cast an instant spell from your hand, it gains rebound."
static GRANTS_REBOUND: CardDef = card(
    "Test Grants Rebound",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts_from(
            Players::You,
            Filter::Types(Types::INSTANT),
            Zone::Hand,
        ))
        .effect(&Effect::OnStack(StackEffect::GainsRebound(
            Objects::TriggeredOn,
        )))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &GAIN,
    &PRINTED,
    &BURIED,
    &WIPE,
    &RETURNS,
    &COPIES,
    &BUYBACK,
    &LEYLINE,
    &ADVENTURE,
    &OMEN,
    &GRANTS_REBOUND,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, GIVER.name),
    (2, GAIN.name),
    (1, PRINTED.name),
    (1, BURIED.name),
    (1, WIPE.name),
    (1, RETURNS.name),
    (1, COPIES.name),
    (1, BUYBACK.name),
    (1, LEYLINE.name),
    (1, ADVENTURE.name),
    (1, OMEN.name),
    (1, GRANTS_REBOUND.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, GIVER.name, Zone::Battlefield);
    g
}

/// Casts `def` from `from` and resolves it. Returns its card, and the number of delayed abilities.
fn resolved(g: &mut Game, def: &CardDef, from: Zone) -> (Slot, usize) {
    let spell = g.give(g.me, def.name, from);
    g.pick(cast(spell));
    g.pass_both();
    (spell, g.s.delayed().len())
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

fn life(g: &Game, player: Seat) -> i16 {
    g.s.player(player).life()
}

/// Answers each decision with its first answer until a card may be cast from exile.
fn to_offer(g: &mut Game) {
    for _ in 0..1000 {
        if g.decide().kind == DecisionKind::CastOffer {
            return;
        }
        g.choose(Choice(0));
    }
    panic!("no card was offered");
}

/// Accepts the open offer to cast a card.
fn accept(g: &mut Game) {
    let d = g.decide();
    let offered = (0..d.len())
        .map(Choice::at)
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })))
        .expect("a cast");
    g.choose(offered);
}

#[test]
fn a_spell_given_rebound_is_cast_again_after_the_giver_has_left_and_then_goes_to_the_graveyard() {
    let mut g = game();
    let (spell, waiting) = resolved(&mut g, &GAIN, Zone::Hand);
    assert_eq!((zone(&g, spell), waiting), (Zone::Exile, 1));
    // The sorcery removes the giver as it resolves, so it has no rebound as it finishes.
    let (wipe, waiting) = resolved(&mut g, &WIPE, Zone::Hand);
    assert_eq!((zone(&g, wipe), waiting), (Zone::Graveyard, 1));
    to_offer(&mut g);
    assert_eq!(g.s.turn().active(), g.me);
    accept(&mut g);
    g.pass_both();
    assert_eq!(life(&g, g.me), 24);
    assert_eq!(zone(&g, spell), Zone::Graveyard);
    assert!(g.s.delayed().is_empty());
}

#[test]
fn the_second_cast_from_exile_does_not_rebound_with_the_giver_still_there() {
    let mut g = game();
    let (spell, _) = resolved(&mut g, &GAIN, Zone::Hand);
    to_offer(&mut g);
    accept(&mut g);
    g.pass_both();
    assert_eq!(zone(&g, spell), Zone::Graveyard);
    assert!(g.s.delayed().is_empty());
}

/// CR 702.88c: "Multiple instances of rebound on the same spell are redundant."
#[test]
fn a_printed_rebound_or_a_second_giver_changes_nothing() {
    let mut g = game();
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let (spell, waiting) = resolved(&mut g, &PRINTED, Zone::Hand);
    assert_eq!((zone(&g, spell), waiting), (Zone::Exile, 1));
    let (_, waiting) = resolved(&mut g, &GAIN, Zone::Hand);
    assert_eq!(waiting, 2);
}

#[test]
fn a_spell_from_the_graveyard_or_one_that_moves_itself_does_not_rebound() {
    let mut g = game();
    let (buried, waiting) = resolved(&mut g, &BURIED, Zone::Graveyard);
    assert_eq!((zone(&g, buried), waiting), (Zone::Graveyard, 0));
    let (returns, waiting) = resolved(&mut g, &RETURNS, Zone::Hand);
    assert_eq!((zone(&g, returns), waiting), (Zone::Hand, 0));
}

#[test]
fn a_countered_spell_does_not_rebound() {
    let mut g = game();
    let slot = g.give(g.me, GAIN.name, Zone::Hand);
    g.pick(cast(slot));
    let spell = g.s.spell(g.s.object_ref(slot)).unwrap();
    let mut game = game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert!(
        crate::facade::actions::counter::counter(&mut game, spell, Zone::Graveyard, None).unwrap()
    );
    assert_eq!(zone(&g, slot), Zone::Graveyard);
    assert!(g.s.delayed().is_empty());
}

#[test]
fn a_copy_of_a_spell_does_not_rebound() {
    let mut g = game();
    let gain = g.give(g.me, GAIN.name, Zone::Hand);
    let copies = g.give(g.me, COPIES.name, Zone::Hand);
    g.pick(cast(gain));
    g.pick(cast(copies));
    // The copying spell, the copy, then the spell itself.
    for _ in 0..3 {
        g.pass_both();
    }
    assert_eq!(life(&g, g.me), 24);
    assert_eq!(
        (zone(&g, gain), zone(&g, copies)),
        (Zone::Exile, Zone::Exile)
    );
    assert_eq!(g.s.delayed().len(), 2);
}

#[test]
fn an_opponents_spell_does_not_rebound() {
    let mut g = game();
    let spell = g.give(g.them, GAIN.name, Zone::Hand);
    g.s.board().set_priority(g.them);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(life(&g, g.them), 22);
    assert_eq!(zone(&g, spell), Zone::Graveyard);
    assert!(g.s.delayed().is_empty());
}

/// Picks `shown` from a two-way replacement choice (`Purpose::Replace`) for `g.me`.
fn choose_replacement(g: &mut Game, shown: Slot) {
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Replace, "{d:?}");
    assert_eq!((d.player, d.len()), (g.me, 2));
    let choice = (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.option(c) == Some(Opt::Object(shown)))
        .expect("replacement source offered");
    g.choose(choice);
}

/// CR 616.1: when a resolving spell cast from hand has both buyback (paid) and rebound,
/// its controller chooses which replacement applies.
#[test]
fn controller_chooses_between_rebound_and_buyback() {
    for use_effect in [false, true] {
        for choose_rebound in [false, true] {
            let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
            let spell = g.give(g.me, BUYBACK.name, Zone::Hand);
            let giver = if use_effect {
                let grant = g.give(g.me, GRANTS_REBOUND.name, Zone::Battlefield);
                g.pick(Opt::cast(spell, FaceIx::FRONT, Castings::only(0)));
                g.pass_both(); // resolve the trigger giving rebound
                grant
            } else {
                let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
                g.pick(Opt::cast(spell, FaceIx::FRONT, Castings::only(0)));
                giver
            };
            g.pass_both();
            choose_replacement(&mut g, if choose_rebound { giver } else { spell });
            if choose_rebound {
                assert_eq!((zone(&g, spell), g.s.delayed().len()), (Zone::Exile, 1));
                to_offer(&mut g);
                accept(&mut g);
                g.pass_both();
                assert_eq!(life(&g, g.me), 24);
                assert_eq!(zone(&g, spell), Zone::Graveyard);
            } else {
                assert_eq!((zone(&g, spell), g.s.delayed().len()), (Zone::Hand, 0));
            }
        }
    }
}

/// CR 616.1: when a resolving spell with rebound (printed, given by a permanent, or given by
/// `StackEffect::GainsRebound`) would also be exiled by a graveyard replacement such as Leyline
/// of the Void, its controller chooses which replacement applies.
#[test]
fn controller_chooses_between_rebound_and_graveyard_replacement() {
    enum Source {
        Printed,
        Giver,
        Effect,
    }
    for source in [Source::Printed, Source::Giver, Source::Effect] {
        for choose_rebound in [false, true] {
            let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
            let leyline = g.give(g.them, LEYLINE.name, Zone::Battlefield);
            let spell = match source {
                Source::Printed => {
                    let spell = g.give(g.me, PRINTED.name, Zone::Hand);
                    g.pick(cast(spell));
                    spell
                }
                Source::Giver => {
                    g.give(g.me, GIVER.name, Zone::Battlefield);
                    let spell = g.give(g.me, GAIN.name, Zone::Hand);
                    g.pick(cast(spell));
                    spell
                }
                Source::Effect => {
                    g.give(g.me, GRANTS_REBOUND.name, Zone::Battlefield);
                    let spell = g.give(g.me, GAIN.name, Zone::Hand);
                    g.pick(cast(spell));
                    g.pass_both(); // resolve the trigger giving rebound
                    spell
                }
            };
            g.pass_both();
            choose_replacement(&mut g, if choose_rebound { spell } else { leyline });
            if choose_rebound {
                assert_eq!((zone(&g, spell), g.s.delayed().len()), (Zone::Exile, 1));
                to_offer(&mut g);
                accept(&mut g);
                g.pass_both();
                assert_eq!(life(&g, g.me), 24);
                assert_eq!(zone(&g, spell), Zone::Exile);
                assert!(g.s.delayed().is_empty());
            } else {
                assert_eq!((zone(&g, spell), g.s.delayed().len()), (Zone::Exile, 0));
            }
        }
    }
}

/// CR 616.1: when an Adventure or Omen cast from hand has rebound, its controller chooses
/// between rebound and the Adventure/Omen replacement as it resolves.
#[test]
fn controller_chooses_between_rebound_and_adventure_or_omen() {
    for (def, inset_zone) in [(&ADVENTURE, Zone::Exile), (&OMEN, Zone::Library)] {
        for use_effect in [false, true] {
            for choose_rebound in [false, true] {
                let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
                let spell = g.give(g.me, def.name, Zone::Hand);
                let giver = if use_effect {
                    let grant = g.give(g.me, GRANTS_REBOUND.name, Zone::Battlefield);
                    g.pick(Opt::cast(spell, FaceIx::BACK, Castings::NONE));
                    g.pass_both(); // resolve the trigger giving rebound
                    grant
                } else {
                    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
                    g.pick(Opt::cast(spell, FaceIx::BACK, Castings::NONE));
                    giver
                };
                g.pass_both();
                choose_replacement(&mut g, if choose_rebound { giver } else { spell });
                if choose_rebound {
                    assert_eq!((zone(&g, spell), g.s.delayed().len()), (Zone::Exile, 1));
                    // Rebound exiled it rather than putting it on an adventure, so its creature
                    // face is not castable from exile right now.
                    let d = g.decide();
                    let can_cast_creature = (0..d.len()).map(Choice::at).any(|c| {
                        d.candidates.option(c)
                            == Some(Opt::cast(spell, FaceIx::FRONT, Castings::NONE))
                    });
                    assert!(!can_cast_creature);
                    to_offer(&mut g);
                    accept(&mut g);
                    g.pass_both();
                    assert_eq!(zone(&g, spell), Zone::Battlefield);
                } else {
                    assert_eq!((zone(&g, spell), g.s.delayed().len()), (inset_zone, 0));
                    if inset_zone == Zone::Exile {
                        // On an adventure: the creature face is castable from exile immediately.
                        g.pick(Opt::cast(spell, FaceIx::FRONT, Castings::NONE));
                        g.pass_both();
                        assert_eq!(zone(&g, spell), Zone::Battlefield);
                    }
                }
            }
        }
    }
}
