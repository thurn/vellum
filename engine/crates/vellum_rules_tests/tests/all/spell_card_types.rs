//! The card types among the spells a player cast this turn (`Tally::SpellCardTypes`), kept as one
//! bit for each type.

use vellum_card::prelude::*;
use vellum_kernel::trackers::Count;

use super::LAND;
use super::cast::{Game, cast};
use super::hexproof_stun::advance;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

/// "You gain 1 life for each card type among spells you've cast this turn."
static RECOUNT: CardDef = card(
    "Test Type Recount",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Tally(Players::You, Tally::SpellCardTypes, Span::ThisTurn),
        })])],
);
/// Three card types, two of which a permanent spell adds to those of [`RECOUNT`].
static RELIC: CardDef = card(
    "Test Type Relic",
    &[Face::EMPTY.cost(ManaCost::NONE).types(
        Types::ARTIFACT
            .union(Types::KINDRED)
            .union(Types::ENCHANTMENT),
    )],
);

static READS: CardTable = CardTable::new(&[&LAND, &RECOUNT, &RELIC]);
static IGNORES: CardTable = CardTable::new(&[&LAND, &RELIC]);

#[test]
fn each_type_of_each_spell_counts_once_until_the_turn_ends() {
    let deck = [(20, LAND.name), (4, RECOUNT.name), (4, RELIC.name)];
    let mut g = Game::with(&READS, &deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let life = i64::from(g.s.player(me).life());
    let types = |g: &Game, player| {
        g.s.tallied(&g.t, Tally::SpellCardTypes, Span::ThisTurn, player)
    };
    for total in [3, 3] {
        let relic = g.give(me, RELIC.name, Zone::Hand);
        g.pick(cast(relic));
        g.pass_both();
        assert_eq!(types(&g, me), total);
    }
    // The resolving spell was cast too, so its own type counts.
    let recount = g.give(me, RECOUNT.name, Zone::Hand);
    g.pick(cast(recount));
    g.pass_both();
    assert_eq!(i64::from(g.s.player(me).life()), life + 4);
    assert_eq!(types(&g, them), 0);

    // Every type a spell can have fits the smallest layout's count.
    let every = Types::PERMANENT
        .union(Types::KINDRED)
        .union(Types::INSTANT)
        .union(Types::SORCERY);
    g.s.note_spell_types(&g.t, me, every)
        .expect("eight bits fit");
    assert_eq!(types(&g, me), 8, "a land is no spell");
    advance(&mut g, them, TurnStep::Upkeep);
    assert_eq!(types(&g, me), 0);
}

#[test]
fn a_game_that_never_asks_keeps_no_types() {
    let deck = [(20, LAND.name), (4, RELIC.name)];
    let mut g = Game::with(&IGNORES, &deck, Profile::EXACT);
    let me = g.me;
    assert_eq!(g.t.tally_place(Count::SpellTypesCast, Span::ThisTurn), None);
    let relic = g.give(me, RELIC.name, Zone::Hand);
    g.pick(cast(relic));
    g.pass_both();
    assert_eq!(
        g.s.tallied(&g.t, Tally::SpellCardTypes, Span::ThisTurn, me),
        0
    );
}
