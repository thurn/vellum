//! Stickers (see CR 123) and tickets (see CR 107.17), through a test device: which stickers may be
//! placed, what they cost, and where they go with the object they are on.
//!
//! Implements: none. Exercises what no scenario of a card shows: the exact options, a stolen
//! object, a token, a merged permanent that becomes two cards, and what triggers.

use vellum_card::prelude::*;
use vellum_card::{ObjectAbility, StickerFace, StickerId, Subject};
use vellum_card::definition::{FaceUse, Shape, card_with_shape};
use vellum_card::effect::build::meld;
use vellum_card::FaceIx;
use vellum_kernel::CardId as _;
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::{Seat, Slot, SlotId as _};
use crate::facade::state::ZoneKey;
use crate::facade::replacement::event::Sink;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Layout, Opt, Profile, Replay,
    Scratch, State, Step, TurnStep, apply, concede, next,
};

const CREATURE_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
const CREATURE_CARD_IN_GRAVEYARD: Objects = Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
};
static CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));
static TWO_NAMES: StickerSpec = StickerSpec {
    limit: 2,
    ..StickerSpec::of(StickerKind::Name)
};
static FREE_SIZE: StickerSpec = StickerSpec {
    free_up_to: Some(&Amount::Fixed(2)),
    ..StickerSpec::of(StickerKind::PowerToughness)
};

const ANY: u8 = 0;
const IN_GRAVEYARD: u8 = 1;
const FLICKER: u8 = 2;
const BOUNCE: u8 = 3;
const DESTROY: u8 = 4;
const TWO: u8 = 5;
const FREE: u8 = 6;

/// "{0}: You may put a sticker on a nonland permanent you own.", the same for a creature card in
/// your graveyard, "{0}: Exile target creature, then return it to the battlefield", "Return target
/// creature to its owner's hand", "Destroy target creature", "You may put up to two name stickers
/// on a nonland permanent you own. You gain that much life. When you do, you gain 10 life", and
/// "You may put a power and toughness sticker with ticket cost 2 or less on a nonland permanent you
/// own without paying that sticker's ticket cost".
static DEVICE: CardDef = card(
    "Test Device",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&may_put_sticker(nonland_permanent_you_own())),
            Ability::activated(Cost::NONE).effect(&may_put_sticker(CREATURE_CARD_IN_GRAVEYARD)),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&sequence(&[
                    exile(target()),
                    return_to_battlefield(Objects::Those),
                ])),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&return_to_hand(target())),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&destroy(target())),
            Ability::activated(Cost::NONE).effect(&may_put_stickers(
                nonland_permanent_you_own(),
                &TWO_NAMES,
                &[
                    Effect::GainLife {
                        player: Players::You,
                        amount: Amount::ThatMany,
                    },
                    reflexive(Condition::Did, 7),
                ],
            )),
            Ability::activated(Cost::NONE).effect(&may_put_stickers(
                nonland_permanent_you_own(),
                &FREE_SIZE,
                &[],
            )),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&gain_life(Players::You, 10)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever you place a sticker, you gain 1 life. If it's an art sticker, instead you gain 5
/// life." and "Creatures you control have trample as long as you control a stickered permanent."
static LISTENER: CardDef = card(
    "Test Listener",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::puts_sticker(
                Players::You,
                None,
                Subject::A(Filter::Any),
            ))
            .effect(&if_else(
                Condition::PlacedSticker(StickerKind::Art),
                &gain_life(Players::You, 5),
                &gain_life(Players::You, 1),
            )),
            Ability::static_ability(&LayerSpec {
                affected: permanents(CREATURE_YOU_CONTROL),
                modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
                condition: Some(Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Stickered(None),
                        Filter::Whose(&Players::You),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever you put a name sticker on a creature, you may return this card from your graveyard to
/// your hand."
static RETURNS: CardDef = card(
    "Test Returning Instant",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::triggered(&Trigger::puts_sticker(
            Players::You,
            Some(StickerKind::Name),
            Subject::A(Filter::Types(Types::CREATURE)),
        ))
        .in_zones(ZoneSet::GRAVEYARD)
        .effect(&may(Players::You, &return_to_hand(this())))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static OGRE: CardDef = card(
    "Test Ogre",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The two cards of a meld pair, each with "{0}: Exile this creature and a creature that is its partner,
/// then meld them."
static LEFT: CardDef = card_with_shape(
    "Test Left Half",
    Shape::Meld {
        with: "Test Right Half",
        into: "Test Whole",
    },
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::NONE).effect(&meld(Filter::Types(Types::CREATURE)))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static RIGHT: CardDef = card_with_shape(
    "Test Right Half",
    Shape::Meld {
        with: "Test Left Half",
        into: "Test Whole",
    },
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::NONE).effect(&meld(Filter::Types(Types::CREATURE)))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static WHOLE: CardDef = card_with_shape(
    "Test Whole",
    Shape::Melded,
    &[Face {
        types: Types::CREATURE,
        power: Some(6),
        toughness: Some(6),
        use_of_face: FaceUse::Melded,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &DEVICE, &LISTENER, &RETURNS, &BEAR, &OGRE, &LEFT, &RIGHT, &WHOLE,
]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (1, "Test Device"),
    (1, "Test Listener"),
    (2, "Test Returning Instant"),
    (8, "Test Bear"),
    (8, "Test Ogre"),
    (1, "Test Left Half"),
    (1, "Test Right Half"),
];

/// Its names are Eldrazi, Guacamole and Tightrope, and its powers and toughnesses 1/4 for two
/// tickets and 5/3 for three.
const SHEET: SheetId = SheetId::new(1);
const NAME: u8 = 0;
const ART: u8 = 3;
const SMALL: u8 = 8;
const LARGE: u8 = 9;

const fn first(slot: u8) -> StickerId {
    StickerId { sheet: 0, slot }
}

/// A game in which this player has the device, `sheets` sheets and `tickets` tickets.
fn game(sheets: u8, tickets: u8) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.t.enable_starting_player_counters();
    let me = g.me;
    g.t.register_sheets(me, &vec![SHEET; usize::from(sheets)]);
    for _ in 0..sheets {
        g.s.give_sheet(me, SHEET).unwrap();
    }
    if tickets > 0 {
        g.s.add_player_counters(me, CounterKind::Ticket, tickets)
            .unwrap();
    }
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    (g, device)
}

/// Activates the device's ability `index`, aims it at `target` if it asks, and resolves it.
fn activate(g: &mut Game, device: Slot, index: u8, target: Option<Slot>) {
    g.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    // A sole legal target is not asked about.
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(target);
    }
    g.pass_both();
}

/// The stickers the question offers, without the option that declines.
fn offered(g: &mut Game) -> Vec<StickerId> {
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::Mode, Purpose::ChooseSticker)
    );
    (d.candidates.options())
        .filter_map(|opt| {
            let Opt::Number(n) = opt else {
                panic!("a sticker is offered as a number, not {opt:?}");
            };
            Purpose::sticker_of_option(n)
        })
        .collect()
}

fn choose(g: &mut Game, sticker: StickerId) {
    g.pick(Opt::Number(Purpose::sticker_option(sticker)));
    if g.current().prompt.purpose == Purpose::NamePosition {
        g.pick(Opt::Number(1));
    }
}

/// Puts `sticker` on `on` with the device's first ability.
fn place(g: &mut Game, device: Slot, on: Slot, sticker: StickerId) {
    activate(g, device, ANY, None);
    g.pick(Opt::Object(on));
    choose(g, sticker);
}

fn on(g: &Game, slot: Slot) -> Vec<StickerId> {
    g.s.stickers(slot).iter().map(|placed| placed.id).collect()
}

fn size(g: &mut Game, slot: Slot) -> (i64, i64) {
    g.current();
    (
        i64::from(g.s.power(&g.t, slot)),
        i64::from(g.s.toughness(&g.t, slot)),
    )
}

fn tickets(g: &Game) -> i64 {
    i64::from(g.s.player_counters_of(g.me, CounterKind::Ticket))
}

fn move_to(g: &mut Game, slot: Slot, zone: Zone) {
    g.s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
}

/// CR 123.3c: a player can't place a sticker they can't pay for. CR 107.17a: they pay by removing
/// that many ticket counters. An ability sticker with no rules text in the game is not offered.
#[test]
fn only_affordable_stickers_are_offered_and_paid_for() {
    let (mut g, device) = game(1, 2);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    activate(&mut g, device, ANY, None);
    g.pick(Opt::Object(bear));
    let all = offered(&mut g);
    let expected: Vec<StickerId> = (0..6).chain([SMALL]).map(first).collect();
    assert_eq!(all, expected);
    choose(&mut g, first(SMALL));
    assert_eq!((tickets(&g), size(&mut g, bear)), (0, (1, 4)));

    // The picture is free, and the paid sticker is spent.
    place(&mut g, device, bear, first(ART));
    assert_eq!(on(&g, bear), [first(SMALL), first(ART)]);
    assert!(g.s.is_stickered(bear, Some(StickerKind::Art)));
    assert!(!g.s.is_stickered(bear, Some(StickerKind::Name)));
}

/// CR 123.3a: "Two stickers are never considered to be the same sticker, even if they have the
/// same text". CR 123.8: the later of two powers and toughnesses applies.
#[test]
fn the_same_sticker_of_two_copies_of_a_sheet_is_two_stickers() {
    let (mut g, device) = game(2, 9);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, first(LARGE));
    assert_eq!(size(&mut g, bear), (5, 3));
    activate(&mut g, device, ANY, None);
    g.pick(Opt::Object(bear));
    let left = offered(&mut g);
    let second = StickerId {
        sheet: 1,
        slot: LARGE,
    };
    assert!(left.contains(&second) && !left.contains(&first(LARGE)));
    choose(
        &mut g,
        StickerId {
            sheet: 1,
            slot: SMALL,
        },
    );
    assert_eq!((size(&mut g, bear), tickets(&g)), ((1, 4), 4));
}

/// CR 123.3b: only an object its player owns takes a sticker, whoever controls it. "A stickered
/// permanent you control" is another question.
#[test]
fn ownership_decides_who_may_sticker_and_control_who_has_a_stickered_permanent() {
    let (mut g, device) = game(1, 0);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, OGRE.name, Zone::Battlefield);
    g.give(me, LISTENER.name, Zone::Battlefield);
    g.s.board().set_controller(theirs, me);
    g.s.board().set_controller(mine, them);
    activate(&mut g, device, ANY, None);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::StickerObject);
    assert!(d.candidates.options().any(|o| o == Opt::Object(mine)));
    assert!(!d.candidates.options().any(|o| o == Opt::Object(theirs)));
    g.pick(Opt::Object(mine));
    choose(&mut g, first(ART));
    // Its controller has the stickered permanent, and this player has none.
    let trample = |g: &mut Game| {
        g.current();
        g.s.derived(theirs).keywords.contains(Keywords::TRAMPLE)
    };
    assert!(!trample(&mut g));
    g.s.board().set_controller(mine, me);
    assert!(trample(&mut g));
    move_to(&mut g, mine, Zone::Hand);
    assert!(!trample(&mut g));
}

/// CR 123.5: "Stickers are retained as that object moves to a public zone", and a hidden zone
/// releases them. CR 123.8: a creature card in a graveyard has the printed values too.
#[test]
fn stickers_stay_through_public_zones_and_are_free_again_in_a_hidden_one() {
    let (mut g, device) = game(1, 3);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, first(ART));
    place(&mut g, device, bear, first(LARGE));
    activate(&mut g, device, FLICKER, Some(bear));
    assert!(g.s.object(bear).on_battlefield());
    assert_eq!(on(&g, bear), [first(ART), first(LARGE)]);
    assert_eq!(size(&mut g, bear), (5, 3));

    activate(&mut g, device, DESTROY, Some(bear));
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(on(&g, bear), [first(ART), first(LARGE)]);
    assert_eq!(size(&mut g, bear), (5, 3));
    let stamps: Vec<u16> = g.s.stickers(bear).iter().map(|p| p.timestamp).collect();
    assert!(stamps[0] < stamps[1]);

    move_to(&mut g, bear, Zone::Battlefield);
    activate(&mut g, device, BOUNCE, Some(bear));
    assert_eq!(on(&g, bear), []);
    assert_eq!(size(&mut g, bear), (2, 2));
    assert_eq!(tickets(&g), 0, "a sticker is paid for again");
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    activate(&mut g, device, ANY, None);
    g.pick(Opt::Object(ogre));
    assert!(offered(&mut g).contains(&first(ART)));
}

/// A token its player owns takes a sticker, which is free again once the token has ceased to exist
/// (see CR 704.5d).
#[test]
fn a_token_that_ceases_to_exist_releases_its_sticker() {
    let (mut g, device) = game(1, 0);
    let card = *(g.s.library(g.me).iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == BEAR.name)
        .unwrap();
    let what = g.s.copiable(card);
    let token = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .unwrap();
    g.s.make_token(&g.t, token, g.me, what).unwrap();
    move_to(&mut g, token, Zone::Battlefield);
    place(&mut g, device, token, first(ART));
    assert_eq!(on(&g, token), [first(ART)]);
    activate(&mut g, device, DESTROY, Some(token));
    g.decide();
    assert_eq!(g.s.object(token).zone(), Zone::Nowhere);
    let unused = g.s.unused_stickers(g.me);
    assert!(unused.iter().any(|&(id, _)| id == first(ART)));
}

/// A saved state is the same in the other layout, with its sheets, stickers and their order.
#[test]
fn stickers_survive_a_change_of_layout() {
    let (mut g, device) = game(2, 3);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, first(LARGE));
    place(&mut g, device, bear, first(NAME));
    g.s.check_invariants(&g.t).unwrap();
    let large = g.s.try_relayout::<vellum_kernel::Large>(&g.t).unwrap();
    let back = large.try_relayout::<vellum_kernel::Small>(&g.t).unwrap();
    assert_eq!(back, g.s);
}

/// A creature card in its owner's graveyard takes one, and a sole object is not asked about.
#[test]
fn a_card_in_a_graveyard_may_be_stickered() {
    let (mut g, device) = game(1, 2);
    let bear = g.give(g.me, BEAR.name, Zone::Graveyard);
    activate(&mut g, device, IN_GRAVEYARD, None);
    assert_eq!(offered(&mut g).len(), 7);
    choose(&mut g, first(SMALL));
    assert_eq!(size(&mut g, bear), (1, 4));
}

/// CR 123.3: with no sheet, or no sticker that may be placed, nothing is asked.
#[test]
fn a_player_with_nothing_to_place_is_not_asked() {
    let (mut g, device) = game(0, 5);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    activate(&mut g, device, ANY, None);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    // Then what follows a placement counts none, and "when you do" does not trigger.
    activate(&mut g, device, TWO, None);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.player(g.me).life(), 20);
    assert_eq!(tickets(&g), 5);
}

#[test]
fn what_follows_counts_the_stickers_placed() {
    let (mut g, device) = game(1, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    activate(&mut g, device, TWO, None);
    g.pick(Opt::Object(bear));
    choose(&mut g, first(NAME));
    g.pick(Opt::Object(bear));
    choose(&mut g, first(NAME + 1));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 32);

    // The one name left, then no more to ask about.
    activate(&mut g, device, TWO, None);
    g.pick(Opt::Object(bear));
    assert_eq!(offered(&mut g), [first(NAME + 2)]);
    g.pick(Opt::Number(Purpose::NO_STICKER));
    assert_eq!(g.s.player(g.me).life(), 32);
}

/// "With ticket cost 2 or less ... without paying that sticker's ticket cost".
#[test]
fn a_free_sticker_costs_no_tickets_and_has_a_cap() {
    let (mut g, device) = game(1, 9);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    activate(&mut g, device, FREE, None);
    g.pick(Opt::Object(bear));
    assert_eq!(offered(&mut g), [first(SMALL)]);
    choose(&mut g, first(SMALL));
    assert_eq!(tickets(&g), 9);
}

/// The event says who placed the sticker, its kind and on what. A sticker that moves with its
/// object is not placed again.
#[test]
fn a_placement_triggers_once_by_its_kind_and_a_move_triggers_nothing() {
    let (mut g, device) = game(1, 0);
    g.give(g.me, LISTENER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let me = g.me;
    place(&mut g, device, bear, first(ART));
    // The kind is known once the object has left.
    move_to(&mut g, bear, Zone::Hand);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 25);
    move_to(&mut g, bear, Zone::Battlefield);
    place(&mut g, device, bear, first(NAME));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 26);
    activate(&mut g, device, FLICKER, Some(bear));
    assert_eq!(on(&g, bear), [first(NAME)]);
    assert!(g.s.stack().is_empty() && g.s.triggers().is_empty());
}

/// The graveyard card that triggered is the one that may return (see CR 400.7), and a sticker of
/// another kind or on a noncreature permanent triggers nothing.
#[test]
fn a_typed_listener_works_in_its_owners_graveyard() {
    let (mut g, device) = game(1, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let first_card = g.give(g.me, RETURNS.name, Zone::Graveyard);
    place(&mut g, device, bear, first(ART));
    place(&mut g, device, device, first(NAME));
    assert!(g.s.stack().is_empty() && g.s.triggers().is_empty());

    place(&mut g, device, bear, first(NAME + 1));
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(first_card).zone(), Zone::Hand);

    // The card leaves and comes back before the ability resolves: a new object.
    move_to(&mut g, first_card, Zone::Graveyard);
    place(&mut g, device, bear, first(NAME + 2));
    g.current();
    move_to(&mut g, first_card, Zone::Exile);
    move_to(&mut g, first_card, Zone::Graveyard);
    g.pass_both();
    if g.current().kind == DecisionKind::YesNo {
        g.pick(Opt::Yes);
    }
    assert_eq!(g.s.object(first_card).zone(), Zone::Graveyard);
}

/// CR 123.5b: a merged permanent has the stickers of its components. CR 123.5c: its owner chooses
/// which of the cards it becomes keeps them all.
#[test]
fn a_merged_permanents_owner_chooses_the_card_that_keeps_its_stickers() {
    for keeper in 0..2 {
        let (mut g, device) = game(1, 0);
        let me = g.me;
        let bear = g.give(me, BEAR.name, Zone::Battlefield);
        let ogre = g.give(me, OGRE.name, Zone::Battlefield);
        place(&mut g, device, bear, first(NAME));
        place(&mut g, device, ogre, first(ART));
        move_to(&mut g, ogre, Zone::Stack);
        let spell = g.s.spell(g.s.object_ref(ogre)).unwrap();
        let permanent = g.s.permanent_at(bear).unwrap();
        let face = vellum_card::FaceIx::FRONT;
        (g.s.merge(&mut Sink::off(), spell, face, permanent, true)).unwrap();
        assert_eq!(on(&g, bear), [first(NAME), first(ART)]);
        assert_eq!(on(&g, ogre), []);

        activate(&mut g, device, DESTROY, Some(bear));
        let d = g.current();
        assert_eq!((d.player, d.prompt.purpose), (me, Purpose::KeepStickers));
        let (keeps, other) = if keeper == 0 {
            (bear, ogre)
        } else {
            (ogre, bear)
        };
        g.pick_object(keeps);
        assert_eq!(on(&g, keeps), [first(NAME), first(ART)]);
        assert_eq!(on(&g, other), []);
        // Then the order of the two in the graveyard, as without stickers.
        assert_eq!(g.current().prompt.purpose, Purpose::PileOrder);
        g.pick_object(bear);
        assert_eq!(g.current().kind, DecisionKind::Priority);
    }
}

/// The cards of a merged permanent exiled and returned by one ability move on before their owner is
/// asked, and the question goes with them. Nothing is asked twice.
#[test]
fn the_choice_of_a_blinked_merged_permanent_waits_for_the_cards_it_became() {
    for keeper in 0..2 {
        let (mut g, device) = game(1, 0);
        let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
        let ogre = g.give(g.me, OGRE.name, Zone::Stack);
        place_on_merged(&mut g, device, bear, ogre);
        activate(&mut g, device, FLICKER, Some(bear));
        for slot in [bear, ogre] {
            assert!(g.s.object(slot).on_battlefield());
        }
        // The order in which the two entered may be asked as well.
        while g.current().prompt.purpose != Purpose::KeepStickers {
            assert_ne!(
                g.current().kind,
                DecisionKind::Priority,
                "it was never asked"
            );
            g.pick_object(bear);
        }
        let (keeps, other) = if keeper == 0 {
            (bear, ogre)
        } else {
            (ogre, bear)
        };
        g.pick_object(keeps);
        while g.current().kind != DecisionKind::Priority {
            assert_ne!(g.current().prompt.purpose, Purpose::KeepStickers);
            g.pick_object(bear);
        }
        assert_eq!((on(&g, keeps), on(&g, other)), (vec![first(ART)], vec![]));
        g.s.check_invariants(&g.t).unwrap();
    }
}

/// A card may have any number of stickers, and all of them go along with it.
#[test]
fn six_stickers_go_along_in_order() {
    let (mut g, device) = game(1, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let six: Vec<StickerId> = (0..6).map(first).collect();
    for &sticker in &six {
        place(&mut g, device, bear, sticker);
    }
    activate(&mut g, device, FLICKER, Some(bear));
    assert_eq!(on(&g, bear), six);
    activate(&mut g, device, DESTROY, Some(bear));
    assert_eq!(on(&g, bear), six);
}

/// Every card goes to a hidden zone, so no sticker is left to ask about.
#[test]
fn a_merged_permanent_that_goes_to_a_hand_keeps_no_sticker() {
    let (mut g, device) = game(1, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let ogre = g.give(g.me, OGRE.name, Zone::Stack);
    place_on_merged(&mut g, device, bear, ogre);
    activate(&mut g, device, BOUNCE, Some(bear));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!((on(&g, bear), on(&g, ogre)), (vec![], vec![]));
}

/// CR 123.5a: the stickers of two melded cards are all on the melded permanent, and "maintain
/// their relative timestamp order". The two cards are exiled first (CR 701.42a), in the same order
/// whichever of them melds them, so the order they have there is the order on the permanent.
#[test]
fn melded_cards_keep_the_order_of_their_stickers() {
    let mut orders = Vec::new();
    for left_melds in [true, false] {
        for left_is_older in [true, false] {
            let (mut g, device) = game(1, 5);
            let left = g.give(g.me, LEFT.name, Zone::Battlefield);
            let right = g.give(g.me, RIGHT.name, Zone::Battlefield);
            let mut stickers = [(left, first(SMALL)), (right, first(LARGE))];
            if !left_is_older {
                stickers.reverse();
            }
            for (card, sticker) in stickers {
                place(&mut g, device, card, sticker);
            }
            let (source, partner) = if left_melds {
                (left, right)
            } else {
                (right, left)
            };

            activate(&mut g, source, 0, None);
            while g.current().kind != DecisionKind::Priority {
                g.pick_object(source);
            }

            assert_eq!(g.s.object(partner).zone(), Zone::Merged);
            let order = on(&g, source);
            let newest = if order.last() == Some(&first(SMALL)) {
                (1, 4)
            } else {
                (5, 3)
            };
            assert_eq!((order.len(), size(&mut g, source)), (2, newest));
            orders.push(order);
            g.s.check_invariants(&g.t).unwrap();
        }
    }
    assert!(orders.iter().all(|order| *order == orders[0]), "{orders:?}");
}

/// CR 800.4a: a player who leaves while another player is being asked which card keeps the
/// stickers takes nothing of that question with them, so it is still asked, and only once.
#[test]
fn a_player_leaving_does_not_repeat_the_question_of_which_card_keeps_the_stickers() {
    let (owner, leaver) = (Seat::P1, Seat::P2);
    let mut t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &CARDS,
        &[DECK; 3],
        &[&[], &[], &[]],
    )
    .unwrap();
    t.register_sheets(owner, &[SHEET]);
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    s.give_sheet(owner, SHEET).unwrap();
    let put = |s: &mut State<Large>, name: &str, to: Zone| {
        let cards = s.zone(ZoneKey::Of(owner, Zone::Library))
            | s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| s.definition_name(&t, slot) == name)
            .expect("a card of that name");
        s.move_object(&mut Sink::off(), slot, to, Place::Top).unwrap();
        slot
    };
    let bear = put(&mut s, BEAR.name, Zone::Battlefield);
    let ogre = put(&mut s, OGRE.name, Zone::Stack);
    let spell = s.spell(s.object_ref(ogre)).unwrap();
    let permanent = s.permanent_at(bear).unwrap();
    (s.merge(&mut Sink::off(), spell, FaceIx::FRONT, permanent, true)).unwrap();
    let stickered = s.object_ref(bear);
    s.put_sticker(
        <Large as Layout>::Card::FIRST,
        stickered,
        first(ART),
        0,
    )
    .unwrap();
    s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)
        .unwrap();

    let mut x = Scratch::recording();
    let decide = |s: &mut State<Large>, x: &mut Scratch<Large>| match next(s, &t, x, &mut Replay)
    {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    };
    let asked = decide(&mut s, &mut x);
    assert_eq!(
        (asked.player, asked.prompt.purpose),
        (owner, Purpose::KeepStickers)
    );
    concede(&mut s, &t, &mut x, leaver);
    let mut d = decide(&mut s, &mut x);
    assert_eq!(
        (d.player, d.prompt.purpose),
        (owner, Purpose::KeepStickers)
    );
    let mut answered = 0;
    while d.kind != DecisionKind::Priority {
        answered += 1;
        assert!(answered <= 2, "the piles are never settled: {d:?}");
        assert_eq!(d.prompt.purpose == Purpose::KeepStickers, answered == 1);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        d = decide(&mut s, &mut x);
    }
    assert_eq!(s.sticker_split(), None);
    s.check_invariants(&t).unwrap();
}

fn place_on_merged(g: &mut Game, device: Slot, bear: Slot, ogre: Slot) {
    let spell = g.s.spell(g.s.object_ref(ogre)).unwrap();
    let permanent = g.s.permanent_at(bear).unwrap();
    let face = vellum_card::FaceIx::FRONT;
    (g.s.merge(&mut Sink::off(), spell, face, permanent, true)).unwrap();
    place(g, device, bear, first(ART));
}

/// CR 123.2a: a player who brought more than three sheets plays with three of them, chosen at
/// random, and one who brought fewer plays with all of them, in order (see CR 123.2b).
#[test]
fn three_registered_sheets_are_chosen_as_the_game_begins() {
    let deal = |brought: [&[SheetId]; 2]| {
        let mut t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
        for (player, sheets) in [Seat::P0, Seat::P1].into_iter().zip(brought) {
            t.register_sheets(player, sheets);
        }
        let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
        super::begin(&t, &mut s);
        s
    };
    let ten: Vec<SheetId> = (1..=10).map(SheetId::new).collect();
    let two = [SheetId::new(7), SheetId::new(7)];
    let s = deal([&ten, &two]);
    let sheets = |player| s.sheets(player).map(|(_, sheet)| sheet).collect::<Vec<_>>();
    let mut chosen = sheets(Seat::P0);
    assert!(chosen.iter().all(|sheet| ten.contains(sheet)));
    chosen.sort_unstable();
    chosen.dedup();
    assert_eq!(chosen.len(), 3);
    assert_eq!(sheets(Seat::P1), two);
    assert_eq!(
        deal([&ten, &two]),
        s,
        "the same seed chooses the same sheets"
    );

    let plain = deal([&[], &[]]);
    assert!(!plain.has_sheets());
}

#[test]
fn the_catalog_has_every_printed_sheet() {
    for number in 1..=SheetId::COUNT {
        let sheet = SheetId::new(number);
        let kinds = |kind| {
            (0..SheetId::SLOTS)
                .filter(|&slot| sheet.sticker(slot).face.kind() == kind)
                .count()
        };
        assert_eq!(StickerKind::ALL.map(kinds), [3, 3, 2, 2], "sheet {number}");
        for slot in 0..SheetId::SLOTS {
            let sticker = sheet.sticker(slot);
            let free = matches!(sticker.face, StickerFace::Name(_) | StickerFace::Art(_));
            assert_eq!(sticker.tickets == 0, free, "sheet {number} slot {slot}");
        }
    }
    let StickerFace::Name(name) = SheetId::new(23).sticker(1).face else {
        panic!("the second sticker of a sheet is a name");
    };
    assert_eq!(name, "Hot Dog");
}
