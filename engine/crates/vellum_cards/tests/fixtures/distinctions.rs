//! Positions that expose an extra trigger, the wrong controller, or an effect
//! lasting beyond its stated turn. Each script must also pass on the real card.

use vellum_card::{Castings, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use super::leak;
use crate::names::{
    BOROMIR_WARDEN_OF_THE_TOWER, BRUTAL_CATHAR, FOREST, GURMAG_ANGLER, HIDDEN_DRAGONSLAYER, ISLAND,
    KARMIC_GUIDE, MASTERY_OF_THE_UNSEEN, NETTLECYST, PLAINS, SIX, SNUFF_OUT, SOUL_WARDEN, SWAMP,
    TENACIOUS_UNDERDOG, UNYIELDING_GATEKEEPER,
};
use crate::{props::Prop, tokens::DETECTIVE_TOKEN};

pub(super) fn for_card(card: &'static str) -> Vec<Scenario> {
    match card {
        BOROMIR_WARDEN_OF_THE_TOWER => vec![NEXT_TURN],
        BRUTAL_CATHAR => vec![OTHER_TARGET],
        HIDDEN_DRAGONSLAYER => vec![shielded_target(card)],
        KARMIC_GUIDE => vec![OTHER_ENTRY],
        MASTERY_OF_THE_UNSEEN => vec![MANIFEST],
        NETTLECYST => vec![ENTRIES],
        SIX => vec![THEIR_GRAVEYARD],
        TENACIOUS_UNDERDOG => vec![BOUNCED],
        UNYIELDING_GATEKEEPER => vec![stolen_target(card, true), stolen_target(card, false)],
        _ => Vec::new(),
    }
}

/// A shield on a creature with enough power to be a legal target reveals
/// whether destroying it forbids regeneration.
fn shielded_target(source: &'static str) -> Scenario {
    Scenario::new("a creature survives destruction after the source turns face up")
        .permanents(P0, leak(vec![Permanent::new(source).face_down()]))
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[Prop::Regeneration])
        .battlefield(P1, &[GURMAG_ANGLER])
        .actions(leak(vec![
            ME.casts(Prop::Regeneration),
            ME.targets(GURMAG_ANGLER),
            Resolve,
            Action::TurnFaceUp {
                player: P0,
                card: source,
            },
            ME.answers(
                DecisionKind::PaymentPlan,
                vellum_scenario::Pick::Plan { i: 0 },
            ),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.controls(GURMAG_ANGLER, 1),
            THEM.tapped(GURMAG_ANGLER, 1),
        ]))
}

/// Steal an artifact before targeting it. On our turn the returned card
/// must stay with us. On their turn the token must go to the thief.
fn stolen_target(source: &'static str, ours: bool) -> Scenario {
    let (thief, owner) = if ours { (ME, THEM) } else { (THEM, ME) };
    let mut game = Scenario::new("the controller of a stolen artifact differs from its owner")
        .at(1, thief.0, TurnStep::PrecombatMain)
        .hand(thief.0, &[Prop::Thief])
        .permanents(P0, leak(vec![Permanent::new(source).face_down()]));
    for player in [ME, THEM] {
        let mut cards = if player.0 == P0 {
            vec![PLAINS; 4]
        } else {
            vec![]
        };
        if player.0 == thief.0 {
            cards.extend([ISLAND; 3]);
        }
        if player.0 == owner.0 {
            cards.push(Prop::ColorlessCreature);
        }
        game = game.battlefield(player.0, leak(cards));
    }
    let mut actions = vec![Action::Cast {
        player: thief.0,
        card: Prop::Thief,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }];
    // Only the player with spare mana gets to choose X.
    if ours {
        actions.push(thief.x(1));
    }
    actions.extend([Resolve, Resolve, thief.controls(Prop::ColorlessCreature, 1)]);
    if !ours {
        actions.push(THEM.passes());
    }
    actions.extend([
        Action::TurnFaceUp {
            player: P0,
            card: source,
        },
        ME.targets(Prop::ColorlessCreature),
        advance_to(1, TurnStep::BeginningOfCombat),
    ]);
    if ours {
        actions.extend([
            ME.tapped(Prop::ColorlessCreature, 1),
            ME.controls(DETECTIVE_TOKEN, 0),
        ]);
    } else {
        actions.extend([
            ME.has(Zone::Exile, Prop::ColorlessCreature, 1),
            THEM.controls(DETECTIVE_TOKEN, 1),
        ]);
    }
    game.actions(leak(actions))
}

/// A final snapshot on the activation turn cannot see whether the
/// effect expires in cleanup. Destroy the only creature next turn.
const NEXT_TURN: Scenario = Scenario::new("indestructible ends before the opponent's turn")
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[BOROMIR_WARDEN_OF_THE_TOWER, Prop::Vanilla])
    .battlefield(P1, &[SWAMP; 4])
    .hand(P1, &[SNUFF_OUT])
    .actions(&[
        ME.activates(BOROMIR_WARDEN_OF_THE_TOWER, 1),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(SNUFF_OUT),
        Resolve,
        ME.has(Zone::Graveyard, Prop::Vanilla, 1),
    ]);

const OTHER_TARGET: Scenario = Scenario::new("ward does not protect a second creature")
    .night()
    .at(2, P1, TurnStep::PrecombatMain)
    .permanents(P0, &[Permanent::new(BRUTAL_CATHAR).transformed()])
    .battlefield(P0, &[Prop::Vanilla])
    .battlefield(P1, &[ISLAND; 3])
    .hand(P1, &[Prop::Removal])
    .actions(&[
        THEM.casts(Prop::Removal),
        THEM.targets(Prop::Vanilla),
        Resolve,
        ME.has(Zone::Hand, Prop::Vanilla, 1),
    ]);

const OTHER_ENTRY: Scenario =
    Scenario::new("another permanent entering does not reanimate a creature")
        .battlefield(P0, &[KARMIC_GUIDE])
        .graveyard(P0, &[Prop::Vanilla])
        .hand(P0, &[PLAINS])
        .actions(&[ME.plays(PLAINS), ME.has(Zone::Graveyard, Prop::Vanilla, 1)]);

/// The opponent has exactly enough mana to cast a spell targeting the
/// face-down creature. Cloaking would give it ward.
const MANIFEST: Scenario = Scenario::new("a manifested card has no ward")
    .battlefield(P0, &[MASTERY_OF_THE_UNSEEN, PLAINS, PLAINS, PLAINS, PLAINS])
    .library(P0, &[Prop::GreenCreature, FOREST])
    .battlefield(P1, &[ISLAND; 3])
    .hand(P1, &[Prop::Removal])
    .actions(&[
        ME.activates(MASTERY_OF_THE_UNSEEN, 1),
        Resolve,
        ME.passes(),
        THEM.casts(Prop::Removal),
        THEM.targets(Prop::GreenCreature),
        ME.has(Zone::Hand, Prop::GreenCreature, 1),
    ]);

/// An extra 0/0 Germ dies immediately, but the life gain records its entry.
const ENTRIES: Scenario = Scenario::new("living weapon creates one Germ in the whole game")
    .battlefield(P0, &[SOUL_WARDEN, PLAINS, PLAINS, PLAINS])
    .hand(P0, &[NETTLECYST])
    .actions(&[ME.casts(NETTLECYST), Resolve, Resolve, Resolve, ME.life(21)]);

/// Flash would let the opponent use retrace during our turn. They have the
/// land to discard and enough mana, but only a bounce spell and passing are legal.
const THEIR_GRAVEYARD: Scenario =
    Scenario::new("the opponent cannot retrace a creature with flash")
        .battlefield(P0, &[SIX])
        .hand(P0, &[FOREST])
        .battlefield(P1, &[ISLAND, ISLAND, SWAMP])
        .hand(P1, &[Prop::Removal, FOREST])
        .graveyard(P1, &[Prop::FlashCreature])
        .actions(&[ME.passes(), THEM.deciding(DecisionKind::Priority, 2)]);

const BOUNCED: Scenario = Scenario::new("a blitzed creature returned to hand did not die")
    .battlefield(P0, &[SWAMP; 4])
    .hand(P0, &[TENACIOUS_UNDERDOG])
    .battlefield(P1, &[ISLAND; 3])
    .hand(P1, &[Prop::Removal])
    .actions(&[
        Action::Cast {
            player: P0,
            card: TENACIOUS_UNDERDOG,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        Resolve,
        ME.passes(),
        THEM.casts(Prop::Removal),
        ME.has(Zone::Hand, TENACIOUS_UNDERDOG, 1),
        ME.has_cards(Zone::Hand, 1),
    ]);

#[test]
fn witnesses_play_the_same_in_both_layouts_and_every_slot_order() {
    let mut failures = Vec::new();
    for def in crate::CARDS.cards() {
        let name = def.name;
        for case in for_card(name) {
            if let Some(error) = crate::card_check::plays_alike_in_every_slot_order(name, &case) {
                failures.push(error);
            } else if let Err(error) =
                vellum_scenario::plays_alike_in_both_layouts(&crate::CARDS, &case)
            {
                failures.push(format!("{name}: {error}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
