//! "Each player loses all unspent mana" ([`PlayersEffect::LoseUnspentMana`]), mana that an effect
//! keeps as steps end included.
//!
//! [`PlayersEffect::LoseUnspentMana`]: vellum_card::PlayersEffect::LoseUnspentMana

use vellum_card::prelude::{
    Ability, CardDef, Effect, Face, Governed, ManaColor, ManaCost, PlayerRules, Players,
    RuleChange, Types, When, card, each_player, lose_unspent_mana,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::{ManaPool, Zone};
use crate::facade::{CardTable, Decklist, Profile};

static DRAIN: CardDef = card(
    "Test Drain",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(
            &[Ability::spell().effect(&Effect::Keyword(&lose_unspent_mana(each_player())))],
        )],
);
/// "You don't lose unspent green mana as steps and phases end."
static KEEPER: CardDef = card(
    "Test Mana Keeper",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Green)),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DRAIN, &KEEPER]);
const DECK: &Decklist = &[(40, LAND.name), (10, DRAIN.name), (10, KEEPER.name)];

#[test]
fn both_pools_empty_though_an_effect_keeps_mana_as_steps_end() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, KEEPER.name, Zone::Battlefield);
    let spell = g.give(me, DRAIN.name, Zone::Hand);
    let mut pool = ManaPool::default();
    pool[ManaColor::Green] = 3;
    pool[ManaColor::Colorless] = 1;
    for player in [me, them] {
        g.s.board().set_mana(player, pool);
    }
    g.pick(cast(spell));
    assert_eq!(g.s.player(me).mana()[ManaColor::Green], 3);
    g.pass_both();
    for player in [me, them] {
        assert_eq!(g.s.player(player).mana().amounts(), [0; 6]);
    }
}
