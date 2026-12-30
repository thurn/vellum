//! "The number of cards you own in exile" as a power ([CR 604.3]): "Characteristic-defining
//! abilities function in all zones." It is read of the controller of a permanent and of the owner
//! of a card elsewhere, and a token in exile is not a card ([CR 111.6]): "A token isn't a card".
//! A token given the size of an exiled card ([`vellum_card::Bring::TokenWithStats`]) takes what the
//! card had in the graveyard.
//!
//! [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::ObjectAbility;
use vellum_card::effect::build;
use vellum_card::filter::with_counter;
use vellum_card::phrases::power_is;
use vellum_card::prelude::{
    Ability, Amount, Bring, CardDef, CastingOption, Cost, CounterKind, Effect, Face, Filter,
    Governed, LayerSpec, ManaCost, Objects, Players, RuleChange, Subtype, Subtypes, TargetSpec,
    Types, When, Zone as CardZone, add_counters, card, cards_in, create_copy, draw, mana, sequence,
    target, those, top_of_library, you,
};
use vellum_kernel::event::Sink;
use vellum_kernel::zone::Place;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::{Seat, Slot, SlotId as _};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, PlayerSet, Profile};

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

/// "You may play lands and cast noncreature spells from among cards you exiled that have fetch
/// counters on them, and you may spend mana as though it were mana of any color to cast those
/// spells."
static ARCANIST: CardDef = card(
    "Test Arcanist",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromYourExile {
                cards: with_counter(CounterKind::Fetch),
                spells: Filter::Not(&Filter::Types(Types::CREATURE)),
            },
            when: When::AsUsual,
        })])],
);
/// "Exile the top card of each player's library and put a fetch counter on each of them."
static FETCHED: Effect = sequence(&[
    build::exile(top_of_library(&Players::EachPlayer, 1)),
    add_counters(those(), CounterKind::Fetch, 1),
]);
static FETCH_SPELL: CardDef = card(
    "Test Fetch Spell",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&FETCHED)])],
);
static FETCHER: CardDef = card(
    "Test Fetcher",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP).effect(&FETCHED)])],
);
static RED_INSTANT: CardDef = card(
    "Test Red Instant",
    &[Face::EMPTY
        .cost(mana("{R}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&draw(you(), 1))])],
);
static VOID_INSTANT: CardDef = card(
    "Test Void Instant",
    &[Face::EMPTY
        .cost(mana("{C}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&draw(you(), 1))])],
);
static BEAST: CardDef = card(
    "Test Beast",
    &[Face::EMPTY
        .cost(mana("{R}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);
static CREATURE_LAND: CardDef = card(
    "Test Creature Land",
    &[Face::EMPTY
        .types(Types::LAND.union(Types::CREATURE))
        .power_toughness(1, 1)],
);
static FETCH_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ARCANIST,
    &FETCH_SPELL,
    &FETCHER,
    &RED_INSTANT,
    &VOID_INSTANT,
    &BEAST,
    &CREATURE_LAND,
]);
const FETCH_DECK: &Decklist = &[
    (20, LAND.name),
    (4, ARCANIST.name),
    (4, FETCH_SPELL.name),
    (4, FETCHER.name),
    (4, RED_INSTANT.name),
    (4, VOID_INSTANT.name),
    (4, BEAST.name),
    (4, CREATURE_LAND.name),
];

/// Has `player`'s artifact exile the top card of each library, with `mine` on top of the starting
/// player's and `theirs` on top of the other's.
fn fetch(g: &mut Game, player: Seat, mine: &str, theirs: &str) -> [Slot; 2] {
    let fetcher = g.give(player, FETCHER.name, Zone::Battlefield);
    let cards = [g.on_top(g.me, mine), g.on_top(g.them, theirs)];
    g.main(player);
    g.pick(Opt::Activate {
        slot: fetcher,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    for card in cards {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
    g.main(g.me);
    cards
}

fn offers_land(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), Opt::PlayLand(slot)).is_some()
}

/// The cards are those that you exiled, whoever owns them, with mana of any color but no colorless
/// mana made from it.
#[test]
fn cards_you_exiled_are_played_with_any_color_of_mana() {
    let mut g = Game::with(&FETCH_CARDS, FETCH_DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    let [red, void] = fetch(&mut g, me, RED_INSTANT.name, VOID_INSTANT.name);
    assert!(!g.offers_cast(red), "nothing allows it yet");
    // The cards were exiled before the permission's permanent entered.
    let arcanist = g.give(me, ARCANIST.name, Zone::Battlefield);
    g.main(me);
    assert!(g.offers_cast(red));
    assert!(!g.offers_cast(void), "white mana is no colorless mana");
    // It has the permission again after it has left and come back.
    (g.s.move_object(&mut Sink::off(), arcanist, Zone::Hand, Place::Top)).unwrap();
    g.main(me);
    assert!(!g.offers_cast(red));
    (g.s.move_object(&mut Sink::off(), arcanist, Zone::Battlefield, Place::Top)).unwrap();
    g.main(me);
    assert!(g.offers_cast(red));
    g.pick(cast(red));
    g.pass_both();
    assert_eq!(g.s.object(red).zone(), Zone::Graveyard);
}

/// Lands take the turn's land play, whatever else they are, and no creature spell is allowed.
#[test]
fn exiled_lands_are_played_and_creature_cards_are_not_cast() {
    let mut g = Game::with(&FETCH_CARDS, FETCH_DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, ARCANIST.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let [land, beast] = fetch(&mut g, me, LAND.name, BEAST.name);
    let [_, creature_land] = fetch(&mut g, me, BEAST.name, CREATURE_LAND.name);
    assert!(!g.offers_cast(beast));
    assert!(offers_land(&mut g, land) && offers_land(&mut g, creature_land));
    g.pick(Opt::PlayLand(creature_land));
    assert_eq!(g.s.object(creature_land).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(creature_land), me);
    assert!(!offers_land(&mut g, land), "one land each turn");
}

/// A card that an opponent exiled is not yours to play, though it has the counter and is your own
/// card. A spell exiles as an ability does.
#[test]
fn only_the_player_who_exiled_a_card_may_play_it() {
    let mut g = Game::with(&FETCH_CARDS, FETCH_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for player in [me, them] {
        g.give(player, ARCANIST.name, Zone::Battlefield);
        g.give(player, LAND.name, Zone::Battlefield);
    }
    let theirs = fetch(&mut g, them, RED_INSTANT.name, RED_INSTANT.name);
    assert!(theirs.iter().all(|&slot| !g.offers_cast(slot)));

    let spell = g.give(me, FETCH_SPELL.name, Zone::Hand);
    let mine = [
        g.on_top(me, RED_INSTANT.name),
        g.on_top(them, RED_INSTANT.name),
    ];
    g.main(me);
    g.pick(cast(spell));
    g.pass_both();
    assert!(mine.iter().all(|&slot| g.offers_cast(slot)));
    g.main(them);
    assert!(theirs.iter().all(|&slot| g.offers_cast(slot)));
    assert!(mine.iter().all(|&slot| !g.offers_cast(slot)));
}

/// A card exiled without the counter is not covered, though the same player exiled it.
#[test]
fn a_card_you_exiled_needs_the_counter() {
    let mut g = Game::with(&FETCH_CARDS, FETCH_DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, ARCANIST.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let [red, _] = fetch(&mut g, me, RED_INSTANT.name, LAND.name);
    assert!(g.offers_cast(red));
    let at = g.s.current(g.s.object_ref(red)).unwrap();
    let _ = g.s.remove_counters(at, CounterKind::Fetch, 1, false);
    g.main(me);
    assert!(!g.offers_cast(red));
}

/// A creature with an instant as its Adventure.
static ADVENTURER: CardDef = vellum_card::card_with_shape(
    "Test Adventurer",
    vellum_card::definition::Shape::Adventure,
    &[
        Face::EMPTY
            .cost(mana("{R}"))
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .for_shape(vellum_card::definition::Shape::Adventure, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Errand")
            .cost(mana("{R}"))
            .types(Types::INSTANT)
            .subtypes(Subtypes::of(&[Subtype::Adventure]))
            .abilities(&[Ability::spell().effect(&draw(you(), 1))])
            .for_shape(vellum_card::definition::Shape::Adventure, FaceIx::BACK),
    ],
);
/// "You may play cards with fetch counters on them from exile", for their own mana.
static KEEPER: CardDef = card(
    "Test Keeper",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromExile {
                cards: with_counter(CounterKind::Fetch),
                any_mana: false,
            },
            when: When::AsUsual,
        })])],
);
static ADVENTURE_CARDS: CardTable =
    CardTable::new(&[&LAND, &ARCANIST, &FETCHER, &ADVENTURER, &KEEPER]);

/// The Adventure of a creature card is a noncreature spell. The mana of any color is for the spells
/// that the permission allows, so it pays for no creature spell that another permission allows.
#[test]
fn an_adventure_is_cast_with_any_color_but_its_creature_is_not() {
    let deck = &[
        (20, LAND.name),
        (2, ARCANIST.name),
        (2, FETCHER.name),
        (2, ADVENTURER.name),
        (2, KEEPER.name),
    ];
    let mut g = Game::with(&ADVENTURE_CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.give(me, ARCANIST.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let [card, _] = fetch(&mut g, me, ADVENTURER.name, LAND.name);
    let offers = |g: &mut Game, face| {
        let option = Opt::Cast {
            slot: card,
            face,
            costs: Castings::NONE,
        };
        index_of(&g.current(), option).is_some()
    };
    assert!(offers(&mut g, FaceIx::BACK));
    assert!(!offers(&mut g, FaceIx::FRONT));
    g.give(me, KEEPER.name, Zone::Battlefield);
    g.main(me);
    assert!(offers(&mut g, FaceIx::BACK));
    assert!(!offers(&mut g, FaceIx::FRONT));
}
