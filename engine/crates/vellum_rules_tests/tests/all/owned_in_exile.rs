//! "The number of cards you own in exile" as a power ([CR 604.3]): "Characteristic-defining
//! abilities function in all zones." It is read of the controller of a permanent and of the owner
//! of a card elsewhere, and a token in exile is not a card ([CR 111.6]): "A token isn't a card".
//! A token given the size of an exiled card ([`vellum_card::Bring::TokenWithStats`]) takes what the
//! card had in the graveyard.
//!
//! [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::effect::build;
use vellum_card::phrases::power_is;
use vellum_card::prelude::{
    Ability, Amount, Bring, CardDef, CastingOption, Effect, Face, Filter, LayerSpec, Objects,
    Players, TargetSpec, Types, Zone as CardZone, card, cards_in, create_copy, draw, mana,
    sequence, target, you,
};
use vellum_kernel::event::Sink;
use vellum_kernel::zone::Place;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Slot, SlotId as _};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, PlayerSet, Profile};

const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

static INSTANT_CARD: CardDef = card("Test Instant", &[Face::EMPTY.types(Types::INSTANT)]);
static SORCERY_CARD: CardDef = card("Test Sorcery", &[Face::EMPTY.types(Types::SORCERY)]);

static DRAKE: CardDef = card(
    "Test Drake",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Sum(
                &Amount::Count(&Objects::All {
                    zone: CardZone::Exile,
                    filter: Filter::All(&[Filter::Owned(&Players::You), INSTANT_OR_SORCERY]),
                }),
                &Amount::Count(&cards_in(
                    CardZone::Graveyard,
                    &Players::You,
                    INSTANT_OR_SORCERY,
                )),
            ))],
        })])],
);

static WANDERER: CardDef = card(
    "Test Wanderer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&Objects::All {
                zone: CardZone::Exile,
                filter: Filter::Owned(&Players::You),
            }))],
        })])],
);

/// "Power is equal to the number of cards with flashback you own in exile."
static ECHO: CardDef = card(
    "Test Echo",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&Objects::All {
                zone: CardZone::Exile,
                filter: Filter::All(&[Filter::Owned(&Players::You), Filter::HasFlashback]),
            }))],
        })])],
);

static RECALL: CardDef = card(
    "Test Recall",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(you(), 1))])
        .casting(&[CastingOption::Flashback {
            cost: mana("{1}"),
            parts: &[],
        }])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WANDERER, &INSTANT_CARD, &SORCERY_CARD, &DRAKE]);
static FLASHBACK_CARDS: CardTable = CardTable::new(&[&LAND, &ECHO, &RECALL]);
const FLASHBACK_DECK: &Decklist = &[(32, "Test Land"), (4, "Test Echo"), (4, "Test Recall")];
const DECK: &Decklist = &[
    (24, "Test Land"),
    (4, "Test Wanderer"),
    (4, "Test Instant"),
    (4, "Test Sorcery"),
    (4, "Test Drake"),
];

fn power(g: &mut Game, slot: Slot) -> i32 {
    g.current();
    i32::from(g.s.power(&g.t, slot))
}

fn exile(g: &mut Game, slot: Slot) {
    (g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)).unwrap();
}

/// The power follows cards into exile and out of it, and a card in hand reads its owner's.
#[test]
fn a_power_follows_the_cards_you_own_in_exile() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Wanderer", Zone::Battlefield);
    let in_hand = g.give(me, "Test Wanderer", Zone::Hand);
    let theirs = g.give(them, "Test Wanderer", Zone::Battlefield);
    assert_eq!(power(&mut g, mine), 0);
    let lands = [(); 3].map(|()| g.give(me, "Test Land", Zone::Hand));
    for land in lands {
        exile(&mut g, land);
    }
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (3, 3));
    assert_eq!(power(&mut g, theirs), 0);
    (g.s.move_object(&mut Sink::off(), lands[0], Zone::Hand, Place::Top)).unwrap();
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (2, 2));
}

/// "You" is whoever controls the permanent now, not its owner.
#[test]
fn a_power_counts_the_controllers_cards_in_exile() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Wanderer", Zone::Battlefield);
    let land = g.give(me, "Test Land", Zone::Hand);
    exile(&mut g, land);
    assert_eq!(power(&mut g, mine), 1);
    g.s.board().set_controller(mine, them);
    assert_eq!(power(&mut g, mine), 0);
}

/// A token in exile, in the moment before it ceases to exist, is no card.
#[test]
fn a_token_in_exile_is_not_counted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let land = g.give(me, "Test Land", Zone::Hand);
    exile(&mut g, land);
    let what = g.s.copiable(land);
    let token = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .unwrap();
    g.s.make_token(&g.t, token, me, what).unwrap();
    exile(&mut g, token);
    assert_eq!(g.s.cards_owned_in_exile(Some(me)), 1);
    assert_eq!(g.s.cards_owned_in_exile(None), 0);
}
/// "Cards with flashback you own in exile" leaves out a card without it, one an opponent owns,
/// and one exiled face down, which "has no characteristics" (see CR 406.3a). A card in hand reads
/// its owner's.
#[test]
fn a_power_counts_only_the_cards_with_flashback_you_own_in_exile() {
    let mut g = Game::with(&FLASHBACK_CARDS, FLASHBACK_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Echo", Zone::Battlefield);
    let in_hand = g.give(me, "Test Echo", Zone::Hand);
    let recall = g.give(me, "Test Recall", Zone::Hand);
    let land = g.give(me, "Test Land", Zone::Hand);
    let theirs = g.give(them, "Test Recall", Zone::Hand);
    exile(&mut g, land);
    exile(&mut g, theirs);
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (0, 0));
    exile(&mut g, recall);
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (1, 1));
    let hidden = g.give(me, "Test Recall", Zone::Hand);
    exile(&mut g, hidden);
    // The power is read while the card is still face up, as it is between the card's move to
    // exile and its turning face down.
    assert_eq!(power(&mut g, mine), 2);
    (g.s).turn_face_down_in_exile(hidden, PlayerSet::default(), false);
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (1, 1));
    (g.s.move_object(&mut Sink::off(), recall, Zone::Hand, Place::Top)).unwrap();
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (0, 0));
}

/// A filtered count of cards you own in exile counts only face-up cards matching the filter
/// (CR 406.3a), combines with graveyard counts, works in all zones (CR 604.3), and follows
/// control changes.
#[test]
fn filtered_exiled_power_excludes_face_down_and_nonmatching_cards() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let drake = g.give(me, "Test Drake", Zone::Battlefield);
    let in_hand = g.give(me, "Test Drake", Zone::Hand);

    let land = g.give(me, "Test Land", Zone::Hand);
    let instant_exiled = g.give(me, "Test Instant", Zone::Hand);
    let sorcery_face_down = g.give(me, "Test Sorcery", Zone::Hand);
    let sorcery_grave = g.give(me, "Test Sorcery", Zone::Hand);
    let their_instant = g.give(them, "Test Instant", Zone::Hand);

    exile(&mut g, land);
    exile(&mut g, instant_exiled);
    exile(&mut g, sorcery_face_down);
    g.s.turn_face_down_in_exile(sorcery_face_down, PlayerSet::NOBODY, false);
    (g.s.move_object(&mut Sink::off(), sorcery_grave, Zone::Graveyard, Place::Top)).unwrap();
    exile(&mut g, their_instant);

    // 1 face-up instant in exile + 1 sorcery in graveyard = 2; land, face-down sorcery, and
    // opponent's exiled instant are all excluded.
    assert_eq!((power(&mut g, drake), power(&mut g, in_hand)), (2, 2));

    // Control change makes "you" the new controller (who owns 1 exiled instant).
    g.s.board().set_controller(drake, them);
    assert_eq!(power(&mut g, drake), 1);
}

static ZOMBIE: CardDef = card(
    "Test Zombie",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(0, 0)],
);

/// "Exile target creature card from a graveyard. Create a Zombie token. Its power is equal to that
/// card's power and its toughness is equal to that card's toughness."
static RITUAL: CardDef = card(
    "Test Ritual",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
            .effect(&sequence(&[
                build::exile(target()),
                Effect::Bring(Bring::TokenWithStats {
                    token: &ZOMBIE,
                    from: target(),
                }),
            ]))],
        ..Face::EMPTY
    }],
)
.creating(&[&ZOMBIE]);

/// "Create a token that's a copy of target creature."
static COUNTERPART: CardDef = card(
    "Test Counterpart",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&create_copy(you(), target()))],
        ..Face::EMPTY
    }],
);

static RITUAL_CARDS: CardTable = CardTable::new(&[&LAND, &WANDERER, &RITUAL, &COUNTERPART]);
const RITUAL_DECK: &Decklist = &[
    (34, "Test Land"),
    (4, "Test Wanderer"),
    (1, "Test Ritual"),
    (1, "Test Counterpart"),
];

/// Casts the free card `name` at `target` and resolves it.
fn cast_at(g: &mut Game, name: &str, target: Slot) {
    let card = g.give(g.me, name, Zone::Hand);
    g.pick(cast(card));
    // The only legal target is chosen without asking.
    if g.current().kind == DecisionKind::Target {
        g.pick_object(target);
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    g.decide();
    g.main(g.me);
}

/// The size of each token named "Test Zombie".
fn zombies(g: &mut Game) -> Vec<(i32, i32)> {
    g.current();
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == "Test Zombie")
        .map(|&slot| {
            let (power, toughness) = (g.s.power(&g.t, slot), g.s.toughness(&g.t, slot));
            (i32::from(power), i32::from(toughness))
        })
        .collect()
}

/// The token's power and toughness are the card's as it last was in the graveyard (see CR 608.2h),
/// each on its own: the card that counts the cards in exile doesn't count itself. They are settled
/// then, so they stay when more cards are exiled and when the card leaves exile, and a copy of the
/// token has them (see CR 111.3).
#[test]
fn a_token_takes_the_size_the_exiled_card_had_in_the_graveyard() {
    let mut g = Game::with(&RITUAL_CARDS, RITUAL_DECK, Profile::EXACT);
    let me = g.me;
    let dead = g.give(me, "Test Wanderer", Zone::Graveyard);
    for _ in 0..2 {
        let land = g.give(me, "Test Land", Zone::Hand);
        exile(&mut g, land);
    }
    assert_eq!(power(&mut g, dead), 2);
    cast_at(&mut g, "Test Ritual", dead);
    assert_eq!(g.s.object(dead).zone(), Zone::Exile);
    assert_eq!(power(&mut g, dead), 3);
    assert_eq!(zombies(&mut g), [(2, 4)]);

    let land = g.give(me, "Test Land", Zone::Hand);
    exile(&mut g, land);
    (g.s.move_object(&mut Sink::off(), dead, Zone::Hand, Place::Top)).unwrap();
    assert_eq!(zombies(&mut g), [(2, 4)]);

    let token = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.definition_name(&g.t, slot) == "Test Zombie")
        .unwrap();
    cast_at(&mut g, "Test Counterpart", token);
    assert_eq!(zombies(&mut g), [(2, 4), (2, 4)]);
}
