//! The card types among the permanents a player sacrificed this turn (`Tally::SacrificedTypes`),
//! kept as one bit for each type.

use vellum_card::prelude::*;
use vellum_kernel::trackers::Count;

use super::LAND;
use super::cast::{Game, cast};
use super::hexproof_stun::advance;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

/// "Sacrifice all artifacts you control. You gain 1 life for each card type among permanents
/// you've sacrificed this turn."
static RECOUNT: CardDef = card(
    "Test Sacrifice Recount",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            sacrifice(permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            Effect::GainLife {
                player: Players::You,
                amount: Amount::Tally(Players::You, Tally::SacrificedTypes, Span::ThisTurn),
            },
        ]))])],
);
/// The same, for a game that asks nothing.
static SWEEP: CardDef = card(
    "Test Sacrifice Sweep",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(
            &[Ability::spell().effect(&sacrifice(permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))))],
        )],
);
/// Three card types, kindred among them.
static RELIC: CardDef = card(
    "Test Sacrifice Relic",
    &[Face::EMPTY.cost(ManaCost::NONE).types(
        Types::ARTIFACT
            .union(Types::KINDRED)
            .union(Types::ENCHANTMENT),
    )],
);

static READS: CardTable = CardTable::new(&[&LAND, &RECOUNT, &RELIC]);
static IGNORES: CardTable = CardTable::new(&[&LAND, &SWEEP, &RELIC]);

#[test]
fn each_type_of_each_sacrificed_permanent_counts_once_until_the_turn_ends() {
    let deck = [(20, LAND.name), (4, RECOUNT.name), (4, RELIC.name)];
    let mut g = Game::with(&READS, &deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let life = i64::from(g.s.player(me).life());
    let types = |g: &Game, player| {
        g.s.tallied(&g.t, Tally::SacrificedTypes, Span::ThisTurn, player)
    };
    g.give(me, RELIC.name, Zone::Battlefield);
    g.give(me, RELIC.name, Zone::Battlefield);
    g.give(them, RELIC.name, Zone::Battlefield);
    let recount = g.give(me, RECOUNT.name, Zone::Hand);
    g.pick(cast(recount));
    g.pass_both();
    assert_eq!(i64::from(g.s.player(me).life()), life + 3);
    assert_eq!((types(&g, me), types(&g, them)), (3, 0));

    // Every type a permanent can have fits the smallest layout's count.
    let every = Types::PERMANENT.union(Types::KINDRED);
    g.s.note_sacrificed_types(&g.t, me, every)
        .expect("seven bits fit");
    assert_eq!(types(&g, me), 7);
    advance(&mut g, them, TurnStep::Upkeep);
    assert_eq!(types(&g, me), 0);
}

#[test]
fn a_game_that_never_asks_keeps_no_types() {
    let deck = [(20, LAND.name), (4, SWEEP.name), (4, RELIC.name)];
    let mut g = Game::with(&IGNORES, &deck, Profile::EXACT);
    let me = g.me;
    assert_eq!(
        g.t.tally_place(Count::SacrificedTypes, Span::ThisTurn),
        None
    );
    g.give(me, RELIC.name, Zone::Battlefield);
    let sweep = g.give(me, SWEEP.name, Zone::Hand);
    g.pick(cast(sweep));
    g.pass_both();
    assert_eq!(
        g.s.tallied(&g.t, Tally::SacrificedTypes, Span::ThisTurn, me),
        0
    );
}
