//! A dead card shuffled with the top of its owner's library
//! ([`KeywordEffect::ShuffleIntoTop`]), and "you may pay {1} and sacrifice it". Tested through
//! decisions with test-only cards.

use vellum_card::effect::build::{destroy, gain_life, if_then, if_you_do, may_pay_cost, sequence};
use vellum_card::mana::mana;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Cost, CostPart, Effect, Face, KeywordEffect, Objects, TargetSpec,
    Trigger, Types, card, target, you,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

/// "When this dies, exile it and the top two cards of your library in a face-down pile. If you
/// do, shuffle that pile and put it back on top of your library."
static PILER: CardDef = card(
    "Test Piler",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(&Trigger::DIES).effect(&Effect::Keyword(
            &KeywordEffect::ShuffleIntoTop {
                card: Objects::TriggeredOnIn(vellum_card::Zone::Graveyard),
                count: Amount::Fixed(2),
            },
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "When this enters, you may pay {1} and sacrifice it. If you do, you gain 3 life."
static OFFERING: CardDef = card(
    "Test Offering",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(mana("{1}"), &[CostPart::SACRIFICE])),
            if_then(if_you_do(), &gain_life(you(), 3)),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static KILL: CardDef = card(
    "Test Kill",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&PILER, &OFFERING, &KILL, &LAND]);

/// Ten lands and one of each other card: enough that the opening hands don't empty a library.
fn game() -> Game {
    let deck = &[
        (10, LAND.name),
        (1, PILER.name),
        (1, OFFERING.name),
        (1, KILL.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g
}

/// Destroys a Piler of the caster's and resolves what that triggers, returning its slot.
fn kill_a_piler(g: &mut Game) -> Slot {
    let me = g.me;
    let piler = g.give(me, PILER.name, Zone::Battlefield);
    let kill = g.give(me, KILL.name, Zone::Hand);
    g.main(me);
    g.pick(cast(kill));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(piler);
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    piler
}

fn named(g: &Game, slot: Slot) -> &str {
    g.s.definition_name(&g.t, slot)
}

#[test]
fn the_dead_card_and_the_top_cards_go_back_on_top_unknown() {
    let mut g = game();
    let me = g.me;
    let before = g.s.library(me).len() - 2;
    kill_a_piler(&mut g);
    assert_eq!(g.s.library(me).len(), before + 1);
    assert!(g.s.in_zone(Zone::Exile).is_empty());
    let top: Vec<Slot> = (g.s.library_cards_from_top(me)).take(3).collect();
    let pilers = top.iter().filter(|&&slot| named(&g, slot) == PILER.name);
    assert_eq!(pilers.count(), 1, "it is among the top three");
    assert!(top.iter().all(|&slot| !g.s.knows(me, slot)));
}

#[test]
fn a_library_shorter_than_the_count_is_shuffled_whole() {
    let mut g = game();
    let me = g.me;
    // Leave the Piler, the Kill and one more card in the library.
    g.give(me, OFFERING.name, Zone::Graveyard);
    for _ in 0..9 {
        g.give(me, LAND.name, Zone::Graveyard);
    }
    let piler = kill_a_piler(&mut g);
    assert_eq!(g.s.object(piler).zone(), Zone::Library);
    assert_eq!(g.s.library(me).len(), 2, "the last land and the Piler");
    assert!(g.s.in_zone(Zone::Exile).is_empty());
}

#[test]
fn a_player_may_pay_and_sacrifice_the_source_or_decline() {
    for pays in [true, false] {
        let mut g = game();
        let me = g.me;
        g.give(me, LAND.name, Zone::Battlefield);
        let offering = g.give(me, OFFERING.name, Zone::Hand);
        g.main(me);
        let life = g.s.player(me).life();
        g.pick(cast(offering));
        while g.current().kind != DecisionKind::ChooseUpTo {
            g.pass_both();
        }
        g.pick(if pays {
            Opt::Object(offering)
        } else {
            Opt::Done
        });
        let (zone, gained) = if pays {
            (Zone::Graveyard, 3)
        } else {
            (Zone::Battlefield, 0)
        };
        assert_eq!(g.s.object(offering).zone(), zone);
        assert_eq!(g.s.player(me).life(), life + gained);
    }
}
