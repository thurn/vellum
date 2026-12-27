//! Life gained that has a player draw cards instead ([`vellum_card::Rewrite::DrawInstead`]), where
//! something else replaces the draws, with test-only cards. The other parts of what Nefarious Lich says
//! are scenarios of its card file.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::card;
use vellum_card::{Players, Replacement};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "If you would gain life, draw that many cards instead."
static LICH: CardDef = card(
    "Test Lich",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::draws_instead_of_gaining(
            Players::You,
        ))])],
);
/// "If you would draw a card, you gain 2 life instead."
static WORSHIP: CardDef = card(
    "Test Worship",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::replacing(&Replacement::draws(Players::You)).effect(&gain_life(you(), 2))
        ])],
);
/// "You gain 3 life."
static GAIN: CardDef = card(
    "Test Gain",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 3))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LICH, &WORSHIP, &GAIN]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Lich"),
    (4, "Test Worship"),
    (4, "Test Gain"),
];

/// Each gain is replaced once: 3 life is three draws, each of which gains 2 life, and that gain is a
/// modified event of the first (see CR 614.5).
#[test]
fn life_gained_for_a_draw_that_replaced_a_gain_is_gained() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Lich", Zone::Battlefield);
    let first = g.give(me, "Test Gain", Zone::Hand);
    g.pick(cast(first));
    g.pass_both();
    g.decide();
    let hand = |g: &Game| g.s.zone(ZoneKey::Of(me, Zone::Hand)).count();
    assert_eq!((g.s.player(me).life(), hand(&g)), (20, 3));

    g.give(me, "Test Worship", Zone::Battlefield);
    let second = g.give(me, "Test Gain", Zone::Hand);
    g.pick(cast(second));
    g.pass_both();
    g.decide();
    assert_eq!((g.s.player(me).life(), hand(&g)), (26, 3));
}
