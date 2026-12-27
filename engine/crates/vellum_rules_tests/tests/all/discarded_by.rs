//! Whose card each of several discarded together was ([`Objects::DiscardedBy`]), and who discarded
//! none of a kind ([`Players::DidntDiscard`]), with test-only sorceries in a game whose players
//! share one graveyard: a card there has no owner to tell who discarded it.

use vellum_card::effect::build::{
    discard, each_opponent, each_player, exists, for_each_player, if_then, lose_life, nonland,
    sequence, that_player,
};
use vellum_card::{Amount, Condition, Effect, Replacement};
use vellum_kernel::format::Format;

use super::cast::{Game, cast};
use super::{LAND, SPELL_A, begin};
use crate::Other as _;
use crate::facade::card::{Ability, CardDef, Face, ManaCost, Objects, Players, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{State, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Profile, Scratch};

/// {0} Sorcery: "Each player discards a card. Each opponent who discarded a card that shares a
/// card type with the card you discarded loses 3 life."
static ALIKE: CardDef = vellum_card::card(
    "Test Alike",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            discard(each_player(), 1),
            for_each_player(
                each_opponent(),
                &if_then(
                    exists(&Objects::Matching(
                        &Objects::DiscardedBy(&Players::ThatPlayer),
                        Filter::SharesCardTypeWith(&Objects::DiscardedBy(&Players::You)),
                    )),
                    &lose_life(that_player(), 3),
                ),
            ),
        ]))])],
);

/// {0} Sorcery: "Each opponent discards a card, then each opponent who didn't discard a nonland
/// card this way loses 3 life."
static NONLAND: CardDef = vellum_card::card(
    "Test Nonland",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            discard(each_opponent(), 1),
            lose_life(Players::DidntDiscard(&nonland()), 3),
        ]))])],
);

/// "Each opponent discards a card. If the discarded card was a sorcery, each opponent loses
/// life equal to its mana value."
static VALUE: CardDef = vellum_card::card(
    "Test Value",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            discard(each_opponent(), 1),
            if_then(
                Condition::Is(Objects::Discarded, Filter::Types(Types::SORCERY)),
                &Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::ManaValue(Objects::Discarded),
                },
            ),
        ]))])],
);

/// A sorcery that reveals itself and shuffles into its owner's library instead of going
/// to a graveyard. Its type matches the other sorcery even in a shared library.
static RETURNING: CardDef = vellum_card::card(
    "Test Returning",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::SORCERY)
        .abilities(&[
            Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SPELL_A, &ALIKE, &NONLAND, &VALUE, &RETURNING]);
const DECK: &Decklist = &[
    (34, LAND.name),
    (1, VALUE.name),
    (1, RETURNING.name),
    (2, SPELL_A.name),
    (1, ALIKE.name),
    (1, NONLAND.name),
];

/// The life the opponent has left of 20 once `spell`, cast in a game with one library and one
/// graveyard for both players, had the two discard the one card of each hand, `mine` and `theirs`.
fn life_after(spell: &CardDef, mine: &str, theirs: &str) -> i64 {
    let t = GameTable::new(Format::SHARED_DECK, &CARDS, [DECK, &[]]).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let me = s.turn().starting_player();
    let them = me.other();
    for player in [me, them] {
        for slot in super::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand))) {
            (s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Bottom)).unwrap();
        }
    }
    let mut give = |player: Seat, name: &str| -> Slot {
        let slot = *(s.library(me).iter())
            .find(|&&slot| s.definition_name(&t, slot) == name)
            .unwrap();
        s.claim(slot, player);
        (s.move_object(&mut Sink::off(), slot, Zone::Hand, Place::Top)).unwrap();
        slot
    };
    let spell = give(me, spell.name);
    let discarded = [give(me, mine), give(them, theirs)];
    let mut g = Game {
        t,
        s,
        x: Scratch::new(),
        me,
        them,
    };
    g.main(me);
    let before = i64::from(g.s.player(them).life());
    g.pick(cast(spell));
    g.pass_both();
    let destination = if theirs == RETURNING.name {
        Zone::Library
    } else {
        Zone::Graveyard
    };
    assert_eq!(g.s.object(discarded[1]).zone(), destination);
    assert!(!g.s.has_owner(discarded[1]));
    20 - (before - i64::from(g.s.player(them).life()))
}

#[test]
fn each_players_own_discard_is_told_apart_in_a_shared_graveyard() {
    assert_eq!(life_after(&ALIKE, LAND.name, LAND.name), 17);
    assert_eq!(life_after(&ALIKE, SPELL_A.name, LAND.name), 20);
    assert_eq!(life_after(&ALIKE, LAND.name, SPELL_A.name), 20);
}

#[test]
fn a_nonland_card_discarded_into_a_shared_graveyard_counts_for_its_discarder() {
    assert_eq!(life_after(&NONLAND, LAND.name, SPELL_A.name), 20);
    assert_eq!(life_after(&NONLAND, LAND.name, LAND.name), 17);
}

#[test]
fn a_revealed_discard_keeps_its_type_and_discarder_through_a_shared_shuffle() {
    assert_eq!(life_after(&ALIKE, RETURNING.name, SPELL_A.name), 17);
    assert_eq!(life_after(&ALIKE, SPELL_A.name, RETURNING.name), 17);
    assert_eq!(life_after(&ALIKE, LAND.name, RETURNING.name), 20);
    assert_eq!(life_after(&NONLAND, LAND.name, RETURNING.name), 20);
}

#[test]
fn a_revealed_discard_keeps_its_mana_value_after_the_shuffle() {
    assert_eq!(life_after(&VALUE, LAND.name, RETURNING.name), 16);
    assert_eq!(life_after(&VALUE, LAND.name, SPELL_A.name), 19);
    assert_eq!(life_after(&VALUE, LAND.name, LAND.name), 20);
}
