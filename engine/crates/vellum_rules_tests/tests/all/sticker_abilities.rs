//! Ability stickers (see CR 123.7): what they give the object they are on, in which order with an
//! effect that removes abilities, and "has all abilities of ability stickers on [objects]"
//! ([`Modification::StickerAbilities`]). Also "the total power of all stickers on [objects]" (see
//! CR 123.8a).
//!
//! Implements: none. Exercises two sheets written here, so that each kind of ability is there.

use vellum_card::prelude::*;
use vellum_card::{
    Castings, FaceIx, ObjectAbility, SheetCard, SheetEntry, StickerId, Supplement, sheet_card,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::{CardIx, Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile};

/// "Exalted, exalted" and "Shadow".
static KEYWORDS: SheetEntry = SheetEntry::new(
    &[Ability::exalted(), Ability::exalted()],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::SHADOW)],
    })],
);

/// "When this permanent dies, you gain 3 life" and "This creature gets +4/+0 as long as you control
/// a creature".
static OTHERS: SheetEntry = SheetEntry::new(
    &[Ability::triggered(&Trigger::DIES).effect(&gain_life(Players::You, 3))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(CREATURE_YOU_CONTROL)),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(4, 0)],
    })],
);

/// "Haste" and "You may cast this card from your graveyard by paying 2 life in addition to paying its
/// other costs".
static RECAST: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })],
    &[Ability::cast_this_from_graveyard_paying(&[CostPart::Life(
        2,
    )])],
);

static SHEETS: [Option<SheetCard>; 4] = [
    Some(sheet_card!(KEYWORDS)),
    Some(sheet_card!(OTHERS)),
    None,
    Some(sheet_card!(RECAST)),
];

/// The two sheets take the places of the first two printed ones, whose names, pictures and sizes they
/// have: 1/4 and 5/3, and 5/1 and 3/6.
const KEYWORD_SHEET: SheetId = SheetId::new(1);
const OTHER_SHEET: SheetId = SheetId::new(2);
const RECAST_SHEET: SheetId = SheetId::new(4);
const FIRST: u8 = SheetId::FIRST_ABILITY;
const SECOND: u8 = FIRST + 1;
const SMALL: u8 = 8;
const LARGE: u8 = 9;

const CREATURE_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
const YOURS: Objects = permanents(Filter::Whose(&Players::You));
static CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

const LOSE: u8 = 0;
const DESTROY: u8 = 1;
const POWERS: u8 = 2;
const TOUGHNESSES: u8 = 3;

/// "{0}: Target creature loses all abilities until end of turn", "{0}: Destroy target creature" and
/// "{0}: You gain life equal to the total power [toughness] of all stickers on permanents you
/// control".
static DEVICE: CardDef = card(
    "Test Device",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&modify(
                    target(),
                    &[Modification::LoseAllAbilities],
                    Duration::EndOfTurn,
                )),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&destroy(target())),
            Ability::activated(Cost::NONE).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::StickerTotal {
                    on: &YOURS,
                    toughness: false,
                },
            }),
            Ability::activated(Cost::NONE).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::StickerTotal {
                    on: &YOURS,
                    toughness: true,
                },
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "This creature has all abilities of ability stickers on other permanents you own and cards in your
/// graveyard."
static MIMIC: CardDef = card(
    "Test Mimic",
    &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(3),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::StickerAbilities(&Objects::And(
                &Objects::Other(&permanents(Filter::Owned(&Players::You))),
                &Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Owned(&Players::You),
                },
            ))],
        })],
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

static GHOUL: CardDef = card(
    "Test Ghoul",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        cost: mana("{1}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Creature cards in all graveyards lose all abilities."
static JAILER: CardDef = card(
    "Test Jailer",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::InZone(Zone::Graveyard),
                Filter::Types(Types::CREATURE),
            ])),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &DEVICE, &MIMIC, &BEAR, &JAILER, &GHOUL]).with_sheets(&SHEETS);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Device"),
    (8, "Test Mimic"),
    (10, "Test Bear"),
    (2, "Test Jailer"),
    (2, "Test Ghoul"),
];

/// A game in which each player has `sheets`, and this player has the device.
fn game(sheets: &[SheetId]) -> (Game, Slot) {
    let brings = Supplement {
        attractions: &[],
        sheets,
    };
    let t = GameTable::with_supplements(
        Format::CONSTRUCTED,
        &CARDS,
        &[DECK, DECK],
        &[],
        &[],
        &[],
        &[brings, brings],
    )
    .unwrap();
    let mut g = Game::at_table(t, Profile::EXACT);
    let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
    (g, device)
}

/// Puts the sticker at `slot` of its owner's sheet at the place `sheet` on `on`.
fn put(g: &mut Game, on: Slot, sheet: u8, slot: u8) {
    let card = g.s.copiable(on).record(&g.t).0;
    let object = g.s.object_ref(on);
    g.s.put_sticker(card, object, StickerId { sheet, slot }, 0)
        .unwrap();
}

fn activate(g: &mut Game, device: Slot, index: u8, target: Option<Slot>) {
    g.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(target);
    }
    g.pass_both();
}

/// How many abilities the permanent was granted.
fn granted(g: &mut Game, slot: Slot) -> usize {
    g.current();
    g.s.check_invariants(&g.t).unwrap();
    g.s.granted_abilities(&g.t, slot).count()
}

fn shadow(g: &mut Game, slot: Slot) -> bool {
    g.current();
    g.s.keywords(&g.t, slot).contains(Keywords::SHADOW)
}

fn power(g: &mut Game, slot: Slot) -> i64 {
    g.current();
    i64::from(g.s.power(&g.t, slot))
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

fn move_to(g: &mut Game, slot: Slot, zone: Zone) {
    g.s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
}

/// CR 613.7: an effect that removes all abilities takes those of the stickers that were there before
/// it, and the printed stickers stay. A sticker put on later gives its abilities again.
#[test]
fn a_removal_takes_the_abilities_of_earlier_stickers_and_leaves_the_stickers() {
    let (mut g, device) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    put(&mut g, bear, 0, FIRST);
    put(&mut g, bear, 0, SECOND);
    assert_eq!((granted(&mut g, bear), shadow(&mut g, bear)), (3, true));

    activate(&mut g, device, LOSE, Some(bear));
    assert_eq!((granted(&mut g, bear), shadow(&mut g, bear)), (0, false));
    assert!(g.s.is_stickered(bear, Some(StickerKind::Ability)));
    assert_eq!(g.s.sticker_grants(&g.t, bear).len(), 3);

    put(&mut g, bear, 1, SECOND);
    assert_eq!((granted(&mut g, bear), power(&mut g, bear)), (1, 6));
}

/// CR 123.3a: the same sticker of two copies of a sheet is two stickers, so its effect applies twice.
#[test]
fn the_same_ability_sticker_twice_gives_its_ability_twice() {
    let (mut g, device) = game(&[OTHER_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    for sheet in [0, 1] {
        put(&mut g, bear, sheet, FIRST);
        put(&mut g, bear, sheet, SECOND);
    }
    assert_eq!((granted(&mut g, bear), power(&mut g, bear)), (4, 10));
    let before = life(&g);
    activate(&mut g, device, DESTROY, Some(bear));
    // Both triggers of the creature that died, in either order.
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(life(&g), before + 6);
}

/// CR 123.7a: an object that lost the ability still has the sticker, so the others have the ability.
/// Two such creatures give each other nothing they were given, only what a sticker of their own
/// prints, and that not to the one with the sticker a second time.
#[test]
fn every_copy_has_the_abilities_of_the_stickers_and_not_of_the_other_copy() {
    let (mut g, device) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let one = g.give(g.me, MIMIC.name, Zone::Battlefield);
    let two = g.give(g.me, MIMIC.name, Zone::Battlefield);
    put(&mut g, bear, 0, FIRST);
    put(&mut g, bear, 0, SECOND);
    assert_eq!(
        [bear, one, two].map(|slot| granted(&mut g, slot)),
        [3, 3, 3]
    );
    assert!(!g.s.is_stickered(one, None));

    activate(&mut g, device, LOSE, Some(bear));
    assert_eq!(
        [bear, one, two].map(|slot| granted(&mut g, slot)),
        [0, 3, 3]
    );
    assert!(shadow(&mut g, one) && !shadow(&mut g, bear));

    put(&mut g, one, 1, SECOND);
    assert_eq!([one, two].map(|slot| granted(&mut g, slot)), [4, 4]);
    assert_eq!([one, two].map(|slot| power(&mut g, slot)), [8, 8]);

    // One that lost its own ability has what a sticker put on it later gives, and no more.
    activate(&mut g, device, LOSE, Some(two));
    assert_eq!([one, two].map(|slot| granted(&mut g, slot)), [4, 0]);
}

/// "You" is the controller of the creature with the ability, and the stickers are on what that player
/// owns, whoever controls it.
#[test]
fn a_new_controller_reads_the_stickers_on_what_they_own() {
    let (mut g, _) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Graveyard);
    let mimic = g.give(me, MIMIC.name, Zone::Battlefield);
    put(&mut g, mine, 0, FIRST);
    put(&mut g, theirs, 0, SECOND);
    assert_eq!((granted(&mut g, mimic), shadow(&mut g, mimic)), (2, false));
    g.s.board().set_controller(mine, them);
    assert_eq!(granted(&mut g, mimic), 2);
    g.s.board().set_controller(mimic, them);
    assert_eq!((granted(&mut g, mimic), shadow(&mut g, mimic)), (1, true));
}

/// A sticker on a card in a graveyard counts, one in exile does not, and one in a hidden zone is gone.
/// CR 123.7: the card in the graveyard has the ability too.
#[test]
fn a_card_in_the_graveyard_gives_its_stickers_abilities_until_it_leaves() {
    let (mut g, device) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let mimic = g.give(g.me, MIMIC.name, Zone::Battlefield);
    put(&mut g, bear, 0, SECOND);
    assert!(shadow(&mut g, mimic));
    activate(&mut g, device, DESTROY, Some(bear));
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert!(shadow(&mut g, bear) && shadow(&mut g, mimic));
    assert_eq!(g.s.card_grants(&g.t, bear).count(), 1);
    move_to(&mut g, bear, Zone::Exile);
    assert!(shadow(&mut g, bear) && !shadow(&mut g, mimic));
    move_to(&mut g, bear, Zone::Graveyard);
    assert!(shadow(&mut g, mimic));
    move_to(&mut g, bear, Zone::Hand);
    assert!(!shadow(&mut g, bear) && !shadow(&mut g, mimic));
    assert_eq!(g.s.card_grants(&g.t, bear).count(), 0);
}

/// CR 613.7k: a sticker gets a new timestamp as its object enters a graveyard, so an effect that was
/// there before takes none of its abilities away, and one that comes later does.
#[test]
fn a_removal_in_graveyards_takes_only_the_abilities_of_earlier_stickers() {
    let (mut g, device) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    put(&mut g, bear, 0, SECOND);
    let jailer = g.give(g.me, JAILER.name, Zone::Battlefield);
    activate(&mut g, device, DESTROY, Some(bear));
    assert!(shadow(&mut g, bear));
    assert_eq!(g.s.card_grants(&g.t, bear).count(), 1);
    move_to(&mut g, jailer, Zone::Hand);
    move_to(&mut g, jailer, Zone::Battlefield);
    assert!(!shadow(&mut g, bear));
    assert_eq!(g.s.card_grants(&g.t, bear).count(), 0);
    let mimic = g.give(g.me, MIMIC.name, Zone::Battlefield);
    assert!(shadow(&mut g, mimic), "the sticker is still there");
}

/// CR 123.8a: every power and toughness sticker counts as printed, both of two on one creature and one
/// on an artifact that is no creature, and none on what another player controls.
#[test]
fn the_total_of_the_stickers_counts_every_printed_size() {
    let (mut g, device) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    put(&mut g, bear, 0, LARGE);
    put(&mut g, bear, 0, SMALL);
    put(&mut g, device, 1, LARGE);
    put(&mut g, theirs, 0, LARGE);
    assert_eq!(power(&mut g, bear), 1);
    let before = life(&g);
    activate(&mut g, device, POWERS, None);
    assert_eq!(life(&g), before + 5 + 1 + 3);
    activate(&mut g, device, TOUGHNESSES, None);
    assert_eq!(life(&g), before + 9 + 3 + 4 + 6);
}

/// The grants of stickers are the same in the other layout.
#[test]
fn granted_stickers_survive_a_change_of_layout() {
    let (mut g, _) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, MIMIC.name, Zone::Battlefield);
    put(&mut g, bear, 0, FIRST);
    put(&mut g, bear, 1, SECOND);
    assert_eq!(granted(&mut g, bear), 3);
    let large = g.s.try_relayout::<vellum_kernel::Large>(&g.t).unwrap();
    large.check_invariants(&g.t).unwrap();
    let back = large.try_relayout::<vellum_kernel::Small>(&g.t).unwrap();
    assert_eq!(back, g.s);
}

/// Both players bring the sheets, so a card table that has no rules text for one offers no ability of
/// it. Here the text of both is there.
#[test]
fn the_table_has_each_sheet_once() {
    let (g, _) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    assert_eq!(
        g.t.registered_sheets(Seat::P1),
        [KEYWORD_SHEET, OTHER_SHEET]
    );
    let grants = |sheet, slot| {
        g.t.sticker_grants::<vellum_kernel::Small>(sheet, slot)
            .map(|grant| grant.grant.get())
            .collect::<Vec<_>>()
    };
    assert_eq!(grants(KEYWORD_SHEET, FIRST), [0, 1]);
    assert_eq!(grants(KEYWORD_SHEET, SECOND), [2]);
    assert!(grants(OTHER_SHEET, SMALL).is_empty());
    assert!(grants(SheetId::new(3), FIRST).is_empty());
}

/// The definition that holds a sheet's abilities is no card, so a player who chooses a card name is
/// not offered it.
#[test]
fn a_sheet_is_no_card_name() {
    let (g, _) = game(&[KEYWORD_SHEET, OTHER_SHEET]);
    let sheet = sheet_card!(KEYWORDS).card.name;
    let name = |&i: &usize| {
        g.t.def(CardIx::new(u8::try_from(i).expect("few cards")))
            .name
    };
    let names: Vec<_> = g.t.names().iter().map(name).collect();
    assert!(
        !names.contains(&sheet) && names.contains(&"Test Device"),
        "{names:?}"
    );
}

/// A creature card in its owner's graveyard with the sticker that lets it be cast from there, a land
/// to pay with, and the card's owner to act in their main phase.
fn a_stickered_card_in_the_graveyard() -> (Game, Slot, Slot) {
    let (mut g, device) = game(&[RECAST_SHEET]);
    let ghoul = g.give(g.me, GHOUL.name, Zone::Battlefield);
    put(&mut g, ghoul, 0, SECOND);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.main(g.me);
    activate(&mut g, device, DESTROY, Some(ghoul));
    assert_eq!(g.s.object(ghoul).zone(), Zone::Graveyard);
    (g, ghoul, device)
}

/// The cast that pays what the sticker asks beside the card's mana cost.
fn recast(slot: Slot) -> Opt {
    Opt::cast(slot, FaceIx::FRONT, Castings::NONE.with_added_way(0))
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

#[test]
fn a_sticker_lets_its_card_be_cast_from_the_graveyard_for_2_life_more() {
    let (mut g, ghoul, _) = a_stickered_card_in_the_graveyard();
    assert!(!offers(&mut g, cast(ghoul)), "not for its mana cost alone");
    let before = life(&g);
    g.pick(recast(ghoul));
    assert_eq!(g.s.object(ghoul).zone(), Zone::Stack);
    assert_eq!(life(&g), before - 2);
    assert_eq!(g.s.card_grants(&g.t, ghoul).count(), 1);
    g.pass_both();
    assert_eq!(g.s.object(ghoul).zone(), Zone::Battlefield);
    assert_eq!(granted(&mut g, ghoul), 1);
}

#[test]
fn a_player_with_1_life_cannot_cast_it_by_its_sticker() {
    let (mut g, ghoul, _) = a_stickered_card_in_the_graveyard();
    let me = g.me;
    g.s.board().set_life(me, 1);
    assert!(!offers(&mut g, recast(ghoul)));
}

#[test]
fn another_player_cannot_cast_it_by_its_sticker() {
    let (mut g, ghoul, _) = a_stickered_card_in_the_graveyard();
    let them = g.s.next_player(g.me);
    g.give(them, LAND.name, Zone::Battlefield);
    g.main(them);
    assert_eq!(g.current().player, them);
    assert!(!g.offers_cast(ghoul));
}

#[test]
fn a_later_removal_takes_the_stickers_permission() {
    let (mut g, ghoul, _) = a_stickered_card_in_the_graveyard();
    assert!(offers(&mut g, recast(ghoul)));
    g.give(g.me, JAILER.name, Zone::Battlefield);
    assert!(!offers(&mut g, recast(ghoul)));
}
