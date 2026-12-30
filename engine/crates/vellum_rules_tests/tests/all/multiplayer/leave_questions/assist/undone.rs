//! A spell with assist cast by a player with priority from exile, a graveyard or a library, whose
//! cast is undone ([CR 734.1]): "the entire action is reversed". The permission it was cast with,
//! and what the cast used up, are as they were.
//!
//! [CR 734.1]: https://yawgatog.com/resources/magic-rules/#R7341

use vellum_card::effect::build::{exile, gain_flashback, permit_cast, sequence, those, you};
use vellum_card::effect::build::{target, top_of_library};
use vellum_card::{CastTerms, Duration, Governed, PlayerRules, RuleChange, TargetKind, When};

use super::*;
use crate::facade::ids::LargeSlot;
use crate::facade::observation::Observation;
use crate::facade::rng::SplitMix64;

/// Each spell is an instant, so that it can be cast again in the next step.
const fn instant(name: &'static str, faces: &'static [Face]) -> CardDef {
    card(name, faces)
}

static HELPED: CardDef = instant(
    "Test Helped",
    &[Face {
        types: Types::INSTANT,
        cost: mana("{3}{W}"),
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        casting: &[CastingOption::Assist],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Exile the top two cards of your library. You may cast one of them this turn."
static IMPULSE: CardDef = card(
    "Test Impulse",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.up_to(1),
            ),
        ]))],
        ..Face::EMPTY
    }],
);
/// "Target card in your graveyard gains flashback until end of turn."
static RECALL: CardDef = card(
    "Test Recall",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)])
            .effect(&gain_flashback(target()))],
        ..Face::EMPTY
    }],
);
/// "You may look at the top card of your library any time. Once each turn, you may cast an instant
/// spell from the top of your library."
static TOP: CardDef = card(
    "Test Top",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
                when: When::AsUsual,
            }),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CastFromLibraryTopOnceEachTurn {
                    spells: Filter::Types(Types::INSTANT),
                },
                when: When::AsUsual,
            }),
        ],
        ..Face::EMPTY
    }],
);
static ZONE_CARDS: CardTable = CardTable::new(&[&LAND, &HELPED, &IMPULSE, &RECALL, &TOP]);
const ZONE_DECK: &Decklist = &[
    (44, "Test Land"),
    (4, "Test Helped"),
    (4, "Test Impulse"),
    (4, "Test Recall"),
    (4, "Test Top"),
];
const FROM: [Zone; 3] = [Zone::Exile, Zone::Graveyard, Zone::Library];

/// P0, with one land, may cast a spell with assist from `from`, and P1 has `theirs` lands to help
/// with. Two cards could be cast in exile, of which P0 may cast one, and two are on top of the
/// library, of which P0 may cast one each turn.
fn permitted(from: Zone, theirs: usize) -> (Table, LargeSlot) {
    let mut g = Table::with(&ZONE_CARDS, ZONE_DECK, TurnStep::PostcombatMain);
    empty_hands(&mut g);
    g.put(Seat::P0, "Test Land", 1, Zone::Battlefield);
    g.put(Seat::P1, "Test Land", theirs, Zone::Battlefield);
    let helped: Vec<_> = crate::fixture_slots(g.s.zone(ZoneKey::Of(Seat::P0, Zone::Library)))
        .filter(|&slot| g.s.definition_name(&g.t, slot) == "Test Helped")
        .take(2)
        .collect();
    match from {
        Zone::Exile => {
            on_top(&mut g, &helped);
            g.put(Seat::P0, "Test Impulse", 1, Zone::Hand);
            resolve_the_only_spell(&mut g);
        }
        Zone::Graveyard => {
            g.s.board().place(helped[0], Zone::Graveyard).unwrap();
            g.put(Seat::P0, "Test Recall", 1, Zone::Hand);
            resolve_the_only_spell(&mut g);
        }
        _ => {
            g.put(Seat::P0, "Test Top", 1, Zone::Battlefield);
            on_top(&mut g, &helped);
        }
    }
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P0));
    let slot = castable(&d)[0];
    assert_eq!(g.s.object(slot).zone(), from);
    (g, slot)
}

fn on_top(g: &mut Table, cards: &[LargeSlot]) {
    for &slot in cards {
        g.s.board().place(slot, Zone::Hand).unwrap();
        g.s.board().place(slot, Zone::Library).unwrap();
    }
    assert_eq!(g.s.library(Seat::P0).last(), cards.last());
}

/// Casts P0's one free spell and has it resolve.
fn resolve_the_only_spell(g: &mut Table) {
    casts(g);
    loop {
        let d = g.decide();
        if g.s.stack().is_empty() && d.kind == DecisionKind::Priority {
            break;
        }
        g.answer_first();
    }
}

fn castable(d: &Decision<Large>) -> Vec<LargeSlot> {
    (d.candidates.options())
        .filter_map(|o| match o {
            Opt::Cast { slot, .. } => Some(slot),
            _ => None,
        })
        .collect()
}

fn pays(g: &mut Table, amount: u64) {
    let (purpose, player, _) = options(g);
    assert_eq!((purpose, player), (Purpose::AssistPay, Seat::P1));
    pick(g, |o| o == Opt::Number(amount));
}

/// Undoing the cast leaves the same game: the same spells are offered in the next step, and the
/// permission is used up by the cast that goes through and not by the one that was undone.
#[test]
fn an_undone_cast_from_any_zone_keeps_its_permission() {
    for from in FROM {
        let (mut g, slot) = permitted(from, 3);
        let offered = castable(&g.decide());
        let before = g.s.object(slot).clone();
        let library = g.s.library(Seat::P0).to_vec();
        pick(
            &mut g,
            |o| matches!(o, Opt::Cast { slot: s, .. } if s == slot),
        );
        assert_eq!(g.s.object(slot).zone(), Zone::Stack);
        pays(&mut g, 0);
        assert_eq!(g.s.object(slot), &before, "{from:?}: the same object");
        assert_eq!(g.s.library(Seat::P0), library);
        assert!(g.s.stack().is_empty());
        assert_eq!(tapped(&g), [0; 4]);
        let d = crate::facade::engine::decision(&g.s, &g.t, &mut g.x.events).unwrap();
        assert!(!castable(&d).contains(&slot), "{from:?}: just undone");
        for player in Seat::ALL.into_iter().take(4) {
            assert!(g.s.knows(player, slot), "everyone saw the spell");
        }

        g.answer_first();
        let d = g.decide();
        assert_eq!(d.player, Seat::P0, "{from:?}");
        assert_eq!(castable(&d), offered, "{from:?}: offered again");
        pick(
            &mut g,
            |o| matches!(o, Opt::Cast { slot: s, .. } if s == slot),
        );
        pays(&mut g, 3);
        assert_eq!(g.s.object(slot).zone(), Zone::Stack);
        assert_eq!(tapped(&g), [1, 3, 0, 0]);
        // P0 has the mana for another spell, and no permission left for it.
        g.put(Seat::P0, "Test Land", 4, Zone::Battlefield);
        assert!(!offers_cast(&mut g), "{from:?}: one cast is all");
    }
}

/// The game is the same but for what is noted so that the same help isn't asked for again.
#[test]
fn nothing_else_of_the_game_changes() {
    for from in [Zone::Exile, Zone::Graveyard] {
        let (mut g, slot) = permitted(from, 3);
        g.decide();
        let before = g.s.canonical_hash();
        pick(
            &mut g,
            |o| matches!(o, Opt::Cast { slot: s, .. } if s == slot),
        );
        pays(&mut g, 0);
        g.s.forget_undone_assists();
        assert_eq!(g.s.canonical_hash(), before, "{from:?}");
    }
}

/// The cast is taken back as the only player who could help leaves, and P0 may still cast the card
/// once they can pay for it alone. The player who left is not brought back with it.
#[test]
fn a_cast_taken_back_as_the_helper_leaves_keeps_its_permission() {
    for from in FROM {
        let (mut g, slot) = permitted(from, 3);
        pick(
            &mut g,
            |o| matches!(o, Opt::Cast { slot: s, .. } if s == slot),
        );
        assert_eq!(g.decide().player, Seat::P1);
        g.concede(Seat::P1);
        assert_eq!(g.s.object(slot).zone(), from);
        assert!(!g.s.players().contains(Seat::P1));
        assert!(!offers_cast(&mut g));
        g.put(Seat::P0, "Test Land", 3, Zone::Battlefield);
        assert!(offers_cast(&mut g), "{from:?}");
    }
}

/// The caster leaves with the spell, and nothing of the cast is kept.
#[test]
fn a_caster_leaves_with_the_spell() {
    for from in FROM {
        let (mut g, slot) = permitted(from, 3);
        pick(
            &mut g,
            |o| matches!(o, Opt::Cast { slot: s, .. } if s == slot),
        );
        g.decide();
        g.concede(Seat::P0);
        assert!(!g.s.may_undo_cast());
        assert!(g.s.stack().is_empty(), "{from:?}");
        g.decide();
    }
}

/// A position dealt for the player who is asked to help deals the kept game the same hidden cards,
/// so an undone cast there tells nothing of the real ones and puts back the card they saw.
#[test]
fn a_sampled_position_undoes_the_cast_with_the_cards_it_was_dealt() {
    let (mut g, slot) = permitted(Zone::Library, 3);
    pick(
        &mut g,
        |o| matches!(o, Opt::Cast { slot: s, .. } if s == slot),
    );
    g.decide();
    let mut rng = SplitMix64::new(5);
    let world = Observation::new(&g.s, Seat::P1).determinize(&g.t, &mut rng);
    let names = |s: &State<Large>, t: &GameTable| -> Vec<_> {
        (s.library(Seat::P0).iter().filter(|&&at| at != slot))
            .map(|&at| s.definition_name(t, at).to_owned())
            .collect()
    };
    let dealt = names(&world, &g.t);
    assert_ne!(dealt, names(&g.s, &g.t), "dealt anew");
    g.s = world;
    pays(&mut g, 0);
    assert_eq!(g.s.definition_name(&g.t, slot), "Test Helped");
    assert_eq!(g.s.library(Seat::P0).last(), Some(&slot));
    assert_eq!(names(&g.s, &g.t), dealt);
}
