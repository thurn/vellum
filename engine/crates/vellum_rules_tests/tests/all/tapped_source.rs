//! An ability that asks whether its own source is tapped, as Rip, Spawn Hunter's does, after
//! the source has left the battlefield: it uses the source as it last existed (CR 608.2h).
//!
//! Implements: none. Exercises what no scenario of a card shows.

use vellum_card::effect::build::{gain_life, if_then, this, you};
use vellum_card::prelude::*;
use vellum_card::{Regeneration, SpecIx};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::{CardTable, Decklist, Opt, Profile};
use vellum_card::ObjectAbility;

/// "{0}: If Test Sentry is tapped, you gain 5 life."
static SENTRY: CardDef = card(
    "Test Sentry",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::activated(Cost::NONE).effect(&if_then(
            Condition::Is(this(), Filter::Tapped),
            &gain_life(you(), 5),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free instant: "Destroy target creature."
static SLAY: CardDef = card(
    "Test Slay",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Destroy {
                objects: Objects::Target(SpecIx::new(0)),
                regeneration: Regeneration::Allowed,
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&SENTRY, &SLAY, &LAND]);
const DECK: &Decklist = &[(20, LAND.name), (1, SENTRY.name), (1, SLAY.name)];

/// The life gained when the sentry is destroyed with its ability on the stack.
fn gained_after_it_left(tapped: bool) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let sentry = g.give(me, SENTRY.name, Zone::Battlefield);
    let slay = g.give(me, SLAY.name, Zone::Hand);
    if tapped {
        g.s.board().set_tapped(sentry, true);
    }
    let life = vellum_kernel::Number::to_i64(g.s.player(me).life());
    g.main(me);
    g.pick(Opt::Activate {
        slot: sentry,
        ability: ObjectAbility::own(0),
    });
    g.pick(cast(slay));
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.object(sentry).zone(), Zone::Graveyard);
    vellum_kernel::Number::to_i64(g.s.player(me).life()) - life
}

#[test]
fn a_source_that_left_tapped_is_still_tapped() {
    assert_eq!(gained_after_it_left(true), 5);
}

#[test]
fn a_source_that_left_untapped_was_not_tapped() {
    assert_eq!(gained_after_it_left(false), 0);
}
