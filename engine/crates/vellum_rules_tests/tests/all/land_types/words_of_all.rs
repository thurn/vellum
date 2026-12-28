//! "All instances of color words in the text of spells and permanents are changed to the chosen
//! color word" ([`Modification::ReadColorWordsAsChosen`], see CR 612.1), with test-only cards.

use vellum_card::effect::build::{change_rule, creature, destroy, permanents, target};
use vellum_card::prelude::not_creature_below_devotion;
use vellum_card::{
    Amount, ChosenKind, ColorWords, Colors, Cost, CostPart, Effect, Filter, Governed, LayerSpec,
    Modification, Players, Replacement, RuleChange, SpellCost, Subject, TargetSpec, Term, TextWord,
    Trigger, TriggerEvent, When, Zone, ZoneSet, mana,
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

const BLACK_SPELLS: Filter = Filter::Colors(Colors::BLACK);

macro_rules! artifact {
    ($name:expr, $abilities:expr) => {
        vellum_card::card(
            $name,
            &[Face {
                types: Types::ARTIFACT,
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

// After the macro that it uses.
mod mana_made;
use mana_made::{CRYSTAL, FORGE, HASTENER};

/// A 1/1 of one color that costs {1}{W}, whatever its color, so that a lone Plains casts it only
/// once something takes {1} off.
macro_rules! creature_spell {
    ($name:expr, $color:expr, $abilities:expr) => {
        vellum_card::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                colors: $color,
                cost: mana("{1}{W}"),
                power: Some(1),
                toughness: Some(1),
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

static PALE: CardDef = creature_spell!("Test Pale Spell", Colors::WHITE, &[]);
static DARK: CardDef = creature_spell!("Test Dark Spell", Colors::BLACK, &[]);

/// "Black spells you cast cost {1} less to cast."
static MEDALLION: CardDef = artifact!(
    "Test Black Medallion",
    &[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        BLACK_SPELLS,
        SpellCost::Less(1),
    ))]
);

/// {0} Sorcery: "Black spells you cast this turn cost {1} less to cast."
static PROMISE: CardDef = vellum_card::card(
    "Test Black Promise",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&change_rule(
            &RuleChange::spell_costs(Players::You, BLACK_SPELLS, SpellCost::Less(1)),
            vellum_card::Duration::EndOfTurn,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Black spells can't be cast."
static BAN: CardDef = artifact!(
    "Test Black Ban",
    &[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(BLACK_SPELLS),
        when: When::Never,
    })]
);

/// "Black spells can't be cast from hands."
static HAND_BAN: CardDef = artifact!(
    "Test Black Hand Ban",
    &[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastFromZone {
            zones: ZoneSet::of(Zone::Hand),
            spells: BLACK_SPELLS,
        },
        when: When::Never,
    })]
);

/// "You may cast black spells as though they had flash."
static HASTE: CardDef = artifact!(
    "Test Black Flash",
    &[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(BLACK_SPELLS),
        when: When::AsInstant,
    })]
);

const DEVOTION: Amount = Amount::Devotion {
    players: Players::You,
    colors: Colors::BLACK,
};

/// "[This]'s power and toughness are each equal to 1 plus your devotion to black."
static AVATAR: CardDef = creature_spell!(
    "Test Black Avatar",
    Colors::BLACK,
    &[Ability::static_ability(&LayerSpec {
        affected: vellum_card::Objects::This,
        condition: None,
        modifications: &[Modification::DefinePt {
            power: Some(&Amount::Plus(1, &DEVOTION)),
            toughness: Some(&Amount::Plus(1, &DEVOTION)),
        }],
    })]
);

/// "As long as your devotion to black is less than one, [this] isn't a creature."
static GOD: CardDef = creature_spell!(
    "Test Black God",
    Colors::BLACK,
    &[not_creature_below_devotion(Colors::BLACK, 1)]
);

/// {0} Sorcery: "You gain life equal to your devotion to black."
static HYMN: CardDef = vellum_card::card(
    "Test Black Hymn",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: DEVOTION,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}: Choose a color. Add an amount of mana of that color equal to your devotion to that
/// color."
static LOTUS: CardDef = artifact!(
    "Test Lotus",
    &[Ability::mana_of(Cost::TAP, &[Term::devotion_to_chosen()])]
);

const NONBLACK: TargetSpec = TargetSpec::permanent(Filter::All(&[
    creature(),
    Filter::Not(&Filter::Colors(Colors::BLACK)),
]));

/// "When this creature dies, destroy target nonblack creature."
static AVENGER: CardDef = creature_spell!(
    "Test Avenger",
    Colors::RED,
    &[Ability::triggered(&Trigger::DIES)
        .target(&NONBLACK)
        .effect(&destroy(target()))]
);

/// [`AVENGER`] for "one or more": "When one or more creatures die, destroy target nonblack
/// creature."
static MOURNER: CardDef = creature_spell!(
    "Test Mourner",
    Colors::RED,
    &[
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::A(creature())).batched())
            .target(&NONBLACK)
            .effect(&destroy(target()))
    ]
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &MISTS, &BANNER, &WHITE, &RITE, &PALE, &DARK, &MEDALLION, &PROMISE, &BAN, &HAND_BAN,
    &HASTE, &AVATAR, &GOD, &HYMN, &LOTUS, &AVENGER, &MOURNER, &CRYSTAL, &HASTENER, &FORGE,
]);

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

/// A game of `card`, with the enchantment, lands and the two spells of [`PALE`] and [`DARK`].
fn game_with(card: &CardDef) -> Game {
    let deck = &[
        (40, LAND.name),
        (2, MISTS.name),
        (2, WHITE.name),
        (2, PALE.name),
        (2, DARK.name),
        (2, card.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

fn leaves(g: &mut Game, slot: Slot) {
    let sink = &mut Sink::off();
    event::move_one(&mut g.s, &g.t, sink, slot, Zone::Graveyard, Reason::Destroy).unwrap();
    refresh(g);
}

/// Whether the spell of each color, white and then black, is offered.
fn offered(g: &mut Game, [pale, dark]: [Slot; 2]) -> [bool; 2] {
    [g.offers_cast(pale), g.offers_cast(dark)]
}

fn spells(g: &mut Game) -> [Slot; 2] {
    [PALE.name, DARK.name].map(|name| g.give(g.me, name, Zone::Hand))
}

/// "Black spells you cast cost {1} less" takes {1} off white ones while "black" reads "white",
/// whether every text changes or only that of the permanent that says it.
#[test]
fn a_cost_change_reads_the_words_of_the_permanent_that_makes_it() {
    let mut g = game_with(&MEDALLION);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let medallion = g.give(g.me, MEDALLION.name, Zone::Battlefield);
    let hand = spells(&mut g);
    refresh(&mut g);
    assert_eq!(offered(&mut g, hand), [false, true]);
    let mists = mists(&mut g, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [true, false]);
    leaves(&mut g, mists);
    assert_eq!(offered(&mut g, hand), [false, true]);

    dye(&mut g, medallion, Colors::BLACK, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [true, false]);
    // A second one, whose text nothing changed, makes the same rule change with other words.
    g.give(g.me, MEDALLION.name, Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(offered(&mut g, hand), [true, true]);
}

/// The total cost worked out as a spell is cast reads the same words: one land pays for it.
#[test]
fn the_cost_paid_reads_the_words_of_the_permanent_that_changes_it() {
    let mut g = game_with(&MEDALLION);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, MEDALLION.name, Zone::Battlefield);
    let [pale, _] = spells(&mut g);
    mists(&mut g, Colors::WHITE);
    g.pick(cast(pale));
    assert_eq!(g.s.object(pale).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(pale).zone(), Zone::Battlefield);
}

/// A resolved effect keeps the words its spell had as it resolved: neither a change that ends nor
/// one that begins afterwards moves them.
#[test]
fn a_resolved_cost_change_keeps_the_words_it_began_with() {
    let mut g = game_with(&PROMISE);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let hand = spells(&mut g);
    let first = g.give(g.me, PROMISE.name, Zone::Hand);
    let mists = mists(&mut g, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [false, false]);
    g.pick(cast(first));
    g.pass_both();
    assert_eq!(offered(&mut g, hand), [true, false]);
    leaves(&mut g, mists);
    assert_eq!(offered(&mut g, hand), [true, false]);

    // The same rule change, started by an effect whose text is as printed.
    let second = g.give(g.me, PROMISE.name, Zone::Hand);
    g.pick(cast(second));
    g.pass_both();
    assert_eq!(offered(&mut g, hand), [true, true]);
    self::mists(&mut g, Colors::GREEN);
    assert_eq!(offered(&mut g, hand), [true, true]);
}

/// "Black spells can't be cast", from anywhere or from a hand, stops white ones instead.
#[test]
fn a_ban_on_casting_reads_the_words_of_the_permanent_that_makes_it() {
    for ban in [&BAN, &HAND_BAN] {
        let mut g = game_with(ban);
        for _ in 0..2 {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let banner = g.give(g.them, ban.name, Zone::Battlefield);
        let hand = spells(&mut g);
        refresh(&mut g);
        assert_eq!(offered(&mut g, hand), [true, false], "{}", ban.name);
        let mists = mists(&mut g, Colors::WHITE);
        assert_eq!(offered(&mut g, hand), [false, true], "{}", ban.name);
        leaves(&mut g, mists);
        dye(&mut g, banner, Colors::BLACK, Colors::GREEN);
        assert_eq!(offered(&mut g, hand), [true, true], "{}", ban.name);
    }
}

/// "You may cast black spells as though they had flash" lets white ones be cast on another
/// player's turn.
#[test]
fn a_permission_to_cast_as_an_instant_reads_the_words_of_its_maker() {
    let mut g = game_with(&HASTE);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.give(g.me, HASTE.name, Zone::Battlefield);
    let hand = spells(&mut g);
    let (me, them) = (g.me, g.them);
    g.main(them);
    g.s.board().set_priority(me);
    refresh(&mut g);
    assert_eq!(offered(&mut g, hand), [false, true]);
    mists(&mut g, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [true, false]);
}

/// "Your devotion to black" counts the white symbols of the permanents' costs: on the battlefield,
/// where the layers read it, in a hand, and in a condition of a static ability.
#[test]
fn a_devotion_reads_the_words_of_the_object_that_names_its_color() {
    let mut g = game_with(&AVATAR);
    let avatar = g.give(g.me, AVATAR.name, Zone::Battlefield);
    refresh(&mut g);
    let held = g.give(g.me, AVATAR.name, Zone::Hand);
    assert_eq!((power(&g, avatar), power(&g, held)), (1, 1));
    mists(&mut g, Colors::WHITE);
    // The Avatar's own {W} and no other. The card in the hand is no spell, so it reads as printed.
    assert_eq!((power(&g, avatar), power(&g, held)), (2, 1));
    dye(&mut g, held, Colors::BLACK, Colors::WHITE);
    assert_eq!(power(&g, held), 2);

    let mut g = game_with(&GOD);
    let god = g.give(g.me, GOD.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!g.s.types(&g.t, god).contains(Types::CREATURE));
    mists(&mut g, Colors::WHITE);
    assert!(g.s.types(&g.t, god).contains(Types::CREATURE));
}

/// A resolving spell counts its devotion through the words it has on the stack.
#[test]
fn a_resolving_devotion_reads_the_words_of_its_spell() {
    let mut g = game_with(&HYMN);
    g.give(g.me, WHITE.name, Zone::Battlefield);
    let first = g.give(g.me, HYMN.name, Zone::Hand);
    refresh(&mut g);
    let life = |g: &Game| vellum_kernel::Number::to_i64(g.s.player(g.me).life());
    let before = life(&g);
    g.pick(cast(first));
    g.pass_both();
    assert_eq!(life(&g), before);
    mists(&mut g, Colors::WHITE);
    let second = g.give(g.me, HYMN.name, Zone::Hand);
    g.pick(cast(second));
    g.pass_both();
    assert_eq!(life(&g), before + 1);
}

/// A color that a player chooses is no word of a card's text: with every color word "black", the
/// devotion to white still makes white mana.
#[test]
fn a_chosen_devotion_color_is_no_word() {
    let mut g = game_with(&LOTUS);
    for _ in 0..2 {
        g.give(g.me, WHITE.name, Zone::Battlefield);
    }
    g.give(g.me, LOTUS.name, Zone::Battlefield);
    let hand = spells(&mut g);
    refresh(&mut g);
    assert_eq!(offered(&mut g, hand), [true, true]);
    mists(&mut g, Colors::BLACK);
    assert_eq!(offered(&mut g, hand), [true, true]);
    g.pick(cast(hand[0]));
    assert_eq!(g.s.object(hand[0]).zone(), Zone::Stack);
}

/// "When this creature dies, destroy target nonblack creature" keeps the words the creature had as
/// it died, though its card in the graveyard reads as printed (see CR 603.10a).
#[test]
fn a_dies_trigger_reads_the_words_its_permanent_died_with() {
    for avenger in [&AVENGER, &MOURNER] {
        for everything in [true, false] {
            let mut g = game_with(avenger);
            let dying = g.give(g.me, avenger.name, Zone::Battlefield);
            let pale = g.give(g.them, PALE.name, Zone::Battlefield);
            let dark = g.give(g.them, DARK.name, Zone::Battlefield);
            refresh(&mut g);
            if everything {
                mists(&mut g, Colors::WHITE);
            } else {
                dye(&mut g, dying, Colors::BLACK, Colors::WHITE);
            }
            leaves(&mut g, dying);
            // "Nonwhite" leaves one creature to target, which is destroyed.
            let _ = g.decide();
            g.pass_both();
            let zones = [pale, dark].map(|slot| g.s.object(slot).zone());
            let expected = [Zone::Battlefield, Zone::Graveyard];
            assert_eq!(zones, expected, "{} {everything}", avenger.name);
        }
    }
}
