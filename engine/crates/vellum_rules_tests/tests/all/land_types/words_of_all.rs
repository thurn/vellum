//! "All instances of color words in the text of spells and permanents are changed to the chosen
//! color word" ([`Modification::ReadColorWordsAsChosen`], see CR 612.1), with test-only cards.

use vellum_card::effect::build::{creature, destroy, permanents, target};
use vellum_card::{
    ChosenKind, ColorWords, Colors, CostPart, Filter, LayerSpec, Modification, Replacement,
    TargetSpec, TextWord, Zone, mana,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::memos::Memo;

use crate::LAND;
use crate::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::{Continuous, Duration};
use crate::facade::{CardTable, Profile, continuous::layers, reference};

/// "As this enchantment enters, choose a color word. All instances of color words in the text of
/// spells and permanents are changed to the chosen color word."
static MISTS: CardDef = vellum_card::card(
    "Test Mists",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::Any),
                condition: None,
                modifications: &[Modification::ReadColorWordsAsChosen],
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Black creatures get +1/+1."
static BANNER: CardDef = vellum_card::card(
    "Test Black Banner",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Colors(Colors::BLACK)])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A white 1/1.
static WHITE: CardDef = vellum_card::card(
    "Test White Creature",
    &[Face {
        types: Types::CREATURE,
        colors: Colors::WHITE,
        cost: mana("{W}"),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {W} Sorcery: "As an additional cost to cast this spell, sacrifice a black creature. Destroy
/// target black creature."
static RITE: CardDef = vellum_card::card(
    "Test Black Rite",
    &[Face {
        types: Types::SORCERY,
        cost: mana("{W}"),
        additional_cost: &[CostPart::sacrifice(Filter::All(&[
            creature(),
            Filter::Colors(Colors::BLACK),
        ]))],
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Colors(Colors::BLACK),
            ])))
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MISTS, &BANNER, &WHITE, &RITE]);

fn game() -> Game {
    let deck = &[
        (30, LAND.name),
        (2, MISTS.name),
        (2, BANNER.name),
        (3, WHITE.name),
        (2, RITE.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// Puts the enchantment onto the battlefield with `color` chosen.
fn mists(g: &mut Game, color: Colors) -> Slot {
    let slot = g.give(g.me, MISTS.name, Zone::Battlefield);
    let chosen = Memo::Chosen(ChosenValue::Color(color));
    g.s.board().remember(slot, chosen).unwrap();
    refresh(g);
    slot
}

fn refresh(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
}

/// Replaces "black" with "red" on the permanent in `slot`.
fn dye(g: &mut Game, slot: Slot, from: Colors, to: Colors) {
    let change = TextWord::Color(from).to(TextWord::Color(to)).unwrap();
    let card = g.s.definition(slot).record(&g.t).0;
    let effect = Continuous::Text(g.s.object_ref(slot), change);
    g.s.start_effect(card, effect, Duration::Indefinite)
        .unwrap();
    refresh(g);
}

fn reads(g: &Game, slot: Slot) -> Colors {
    ColorWords::new(Colors::BLACK).read(&g.s.words_of(slot))
}

fn power(g: &Game, slot: Slot) -> i64 {
    vellum_kernel::Number::to_i64(g.s.power(&g.t, slot))
}

#[test]
fn every_permanent_reads_the_chosen_word_until_the_enchantment_leaves() {
    let mut g = game();
    let banner = g.give(g.them, BANNER.name, Zone::Battlefield);
    let white = g.give(g.me, WHITE.name, Zone::Battlefield);
    let held = g.give(g.me, BANNER.name, Zone::Hand);
    refresh(&mut g);
    assert_eq!(power(&g, white), 1);

    let mists = mists(&mut g, Colors::WHITE);
    assert_eq!(reads(&g, banner), Colors::WHITE);
    assert_eq!(power(&g, white), 2);
    // A card in a hand is neither a spell nor a permanent, but reads as the spell it would be.
    assert_eq!(reads(&g, held), Colors::BLACK);
    let as_spell = g.s.words_as_spell(held);
    assert_eq!(
        ColorWords::new(Colors::BLACK).read(&as_spell),
        Colors::WHITE
    );

    event::move_one(
        &mut g.s,
        &g.t,
        &mut Sink::off(),
        mists,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    refresh(&mut g);
    assert_eq!(reads(&g, banner), Colors::BLACK);
    assert_eq!(power(&g, white), 1);
}

/// Text changes apply in timestamp order (see CR 613.7): one that began before the enchantment
/// entered is overwritten, and one that began after it changes the chosen word.
#[test]
fn text_changes_apply_in_timestamp_order() {
    let mut g = game();
    let before = g.give(g.me, BANNER.name, Zone::Battlefield);
    dye(&mut g, before, Colors::BLACK, Colors::RED);
    assert_eq!(reads(&g, before), Colors::RED);
    mists(&mut g, Colors::WHITE);
    assert_eq!(reads(&g, before), Colors::WHITE);

    let after = g.give(g.me, BANNER.name, Zone::Battlefield);
    dye(&mut g, after, Colors::WHITE, Colors::GREEN);
    assert_eq!(reads(&g, after), Colors::GREEN);
    // The second enchantment is the later one.
    mists(&mut g, Colors::BLUE);
    assert_eq!(reads(&g, before), Colors::BLUE);
    assert_eq!(reads(&g, after), Colors::BLUE);
}

/// A spell's targets and additional cost are read with the chosen word while its card is still in
/// the hand: with no black creature anywhere, two white ones let it be cast.
#[test]
fn a_card_is_offered_as_the_spell_it_would_be() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, LAND.name, Zone::Battlefield);
    let fodder = g.give(me, WHITE.name, Zone::Battlefield);
    let victim = g.give(them, WHITE.name, Zone::Battlefield);
    let rite = g.give(me, RITE.name, Zone::Hand);
    refresh(&mut g);
    assert!(!g.offers_cast(rite));
    mists(&mut g, Colors::WHITE);
    assert!(g.offers_cast(rite));
    g.pick(cast(rite));
    g.pick_object(victim);
    // The only white creature I control pays the cost.
    assert_eq!(g.s.object(fodder).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(rite).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(victim).zone(), Zone::Graveyard);
}
