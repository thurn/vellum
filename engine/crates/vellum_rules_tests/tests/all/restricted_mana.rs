//! Restricted mana of more than one unit, restricted mana that pays for activated abilities,
//! and the colorless and colored filters ([CR 106.6]): "Some spells or abilities that produce
//! mana restrict how that mana can be spent ... This doesn't affect the mana's type."
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    AbilityIx, AlsoPays, ManaCost, ManaRestriction, ObjectAbility, Subtype, Words,
    Zone as CardZone, ZoneSet,
};

use super::cast::{Game, cast};
use super::outlet_payment::PRICED_CREATURE;
use crate::facade::card::{
    Ability, CardDef, Colors, Cost, CostPart, Face, FaceIx, Keywords, LayerSpec, ManaColor,
    ManaSet, Modification, Objects, Types,
};
use crate::facade::decision::DecisionKind;
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::fixed::Full;
use crate::facade::ids::{Slot, SlotId};
use crate::facade::layout::{Large, Layout};
use crate::facade::mana::{self, Keyworded, Paying};
use crate::facade::state::Zone;
use crate::facade::{Bitboard, CardTable, Decklist, Opt, Payment, Profile};
use vellum_kernel::mana_memory::Keeps;

const COLORLESS: u8 = 1 << 5;

const COLORLESS_ELDRAZI: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Eldrazi), Filter::Colorless]);

/// "Spend this mana only to cast colorless Eldrazi spells or activate abilities of colorless
/// Eldrazi."
static ELDRAZI_ONLY: ManaRestriction = ManaRestriction {
    cast: COLORLESS_ELDRAZI,
    from: vellum_card::ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&COLORLESS_ELDRAZI),
    rider: None,
};

/// "Spend this mana only to activate an ability of an Eldrazi source."
static ELDRAZI_SOURCES: ManaRestriction = ManaRestriction {
    cast: Filter::Not(&Filter::Any),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&COLORLESS_ELDRAZI),
    rider: None,
};

const LAND: Face = Face {
    types: Types::LAND,
    ..Face::EMPTY
};

/// "{T}: Add {C}. {T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells or
/// activate abilities of colorless Eldrazi."
static TEMPLE: CardDef = vellum_card::card(
    "Test Temple",
    &[LAND.abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: COLORLESS,
            amount: 1,
        }),
        Ability::tap_for_mana(ManaSet {
            colors: COLORLESS,
            amount: 2,
        })
        .spent_only(&ELDRAZI_ONLY),
    ])],
);

/// The Temple's restricted ability alone, so that a payment can only tap for two restricted
/// mana.
static PAIR: CardDef = vellum_card::card(
    "Test Restricted Pair",
    &[LAND.abilities(&[Ability::tap_for_mana(ManaSet {
        colors: COLORLESS,
        amount: 2,
    })
    .spent_only(&ELDRAZI_ONLY)])],
);

/// "{T}: Add {C}{C}. Spend this mana only to activate an ability of an Eldrazi source."
static SOURCES: CardDef = vellum_card::card(
    "Test Source Mana",
    &[LAND.abilities(&[Ability::tap_for_mana(ManaSet {
        colors: COLORLESS,
        amount: 2,
    })
    .spent_only(&ELDRAZI_SOURCES)])],
);

/// "{T}: Add two mana of any one color. Spend this mana only to cast colorless Eldrazi spells or
/// activate abilities of colorless Eldrazi."
static ONE_COLOR: CardDef = vellum_card::card(
    "Test One Color",
    &[LAND.abilities(&[Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&ELDRAZI_ONLY)])],
);

/// A green Eldrazi with devoid, so colorless. "{2}: You gain 1 life." on the battlefield, and
/// the same from the graveyard.
static SPAWNER: CardDef = vellum_card::card(
    "Test Devoid Eldrazi",
    &[Face {
        types: Types::CREATURE,
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[Subtype::Eldrazi])),
        keywords: Keywords::DEVOID,
        colors: Colors::GREEN,
        cost: vellum_card::mana("{2}"),
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::activated(Cost::mana(vellum_card::mana("{2}"))).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(vellum_card::mana("{2}")))
                .effect(&gain_life(you(), 1))
                .in_graveyard(),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A colorless Eldrazi costing {1}.
static SCION: CardDef = vellum_card::card(
    "Test Small Eldrazi",
    &[Face {
        types: Types::CREATURE,
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[Subtype::Eldrazi])),
        cost: vellum_card::mana("{1}"),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A colorless artifact creature that is no Eldrazi.
static CONSTRUCT: CardDef = vellum_card::card(
    "Test Construct",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        cost: vellum_card::mana("{2}"),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Artifacts are blue."
static PAINT: CardDef = vellum_card::card(
    "Test Blue Artifacts",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT),
            },
            condition: None,
            modifications: &[Modification::AddColors(Colors::BLUE)],
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &TEMPLE, &PAIR, &SPAWNER, &SCION, &CONSTRUCT, &PAINT, &SOURCES,
]);

const DECK: &Decklist = &[
    (6, "Test Temple"),
    (6, "Test Restricted Pair"),
    (4, "Test Devoid Eldrazi"),
    (4, "Test Small Eldrazi"),
    (4, "Test Construct"),
    (1, "Test Blue Artifacts"),
    (2, "Test Source Mana"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn generic(n: u8) -> ManaCost {
    ManaCost::generic(n)
}

/// Whether `g.me` can pay `cost` for casting the card in `slot`, the layers brought up to date
/// first.
fn pays_casting(g: &mut Game, cost: ManaCost, slot: Slot) -> Result<bool, Full> {
    // Only the layers are refreshed, not `g.current()`: with more restricted sources than a
    // `Small` game holds, the decision is `Full` (the game widens before offering it), and
    // `current` unwraps it.
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let paying = Paying::casting(&g.s, &g.t, slot, FaceIx::FRONT);
    mana::payable(&g.s, &g.t, g.me, cost, Bitboard::EMPTY, paying)
}

/// Takes the only payment plan, if the payment asks for one, back to priority.
fn finish_payment(g: &mut Game) {
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
}

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    }
}

/// A source of two restricted mana pays two of a colorless Eldrazi spell's cost, and none of
/// another spell's.
#[test]
fn two_restricted_mana_pay_two_of_a_matching_spell_and_none_of_another() {
    let mut g = game();
    let pair = g.give(g.me, PAIR.name, Zone::Battlefield);
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
    let construct = g.give(g.me, CONSTRUCT.name, Zone::Hand);
    assert_eq!(pays_casting(&mut g, generic(2), eldrazi), Ok(true));
    assert_eq!(pays_casting(&mut g, generic(3), eldrazi), Ok(false));
    assert_eq!(pays_casting(&mut g, generic(1), construct), Ok(false));

    assert!(g.offers_cast(eldrazi));
    assert!(!g.offers_cast(construct));
    g.pick(cast(eldrazi));
    finish_payment(&mut g);
    assert_eq!(g.s.object(eldrazi).zone(), Zone::Stack);
    assert!(g.s.object(pair).is_tapped());
    assert!(g.s.player(g.me).remembered_mana().is_empty());
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
}

/// Apart from [`CARDS`], whose payments need no search for one color.
static ONE_COLOR_CARDS: CardTable = CardTable::new(&[&ONE_COLOR, &SPAWNER, &DEVOID_PAIR]);

/// Two restricted mana of any one color are two of the same color: they pay {G}{G} and {1}{U}, and
/// not {G}{U}.
#[test]
fn two_restricted_mana_of_any_one_color_are_never_two_colors() {
    let deck: &Decklist = &[(10, "Test One Color"), (10, "Test Devoid Eldrazi")];
    let mut g = Game::with(&ONE_COLOR_CARDS, deck, Profile::EXACT);
    g.give(g.me, ONE_COLOR.name, Zone::Battlefield);
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
    for (cost, paid) in [("{G}{G}", true), ("{1}{U}", true), ("{G}{U}", false)] {
        let cost = vellum_card::mana(cost);
        assert_eq!(pays_casting(&mut g, cost, eldrazi), Ok(paid), "{cost:?}");
    }
}

/// The spells offered agree: two restricted mana of any one color alone cast a {2} Eldrazi, and a
/// {U}{R} one only with the other color from a second source.
#[test]
fn restricted_mana_of_any_one_color_offers_the_spells_it_pays_for() {
    let deck: &Decklist = &[
        (8, ONE_COLOR.name),
        (6, SPAWNER.name),
        (6, DEVOID_PAIR.name),
    ];
    let mut g = Game::with(&ONE_COLOR_CARDS, deck, Profile::EXACT);
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
    let pair = g.give(g.me, DEVOID_PAIR.name, Zone::Hand);
    assert!(!g.offers_cast(eldrazi) && !g.offers_cast(pair));
    g.give(g.me, ONE_COLOR.name, Zone::Battlefield);
    assert!(g.offers_cast(eldrazi) && !g.offers_cast(pair));
    g.give(g.me, ONE_COLOR.name, Zone::Battlefield);
    assert!(g.offers_cast(pair));
    g.pick(cast(pair));
    finish_payment(&mut g);
    assert_eq!(g.s.object(pair).zone(), Zone::Stack);
}

/// Even when a priced ability enables the sequence search, both abilities of the Temple
/// are available but share one tap. Spending its restricted mana leaves no second tap.
#[test]
fn restricted_and_unrestricted_mana_share_one_tap() {
    static SOURCES: CardTable = CardTable::new(&[&TEMPLE, &SPAWNER, &CONSTRUCT, &PRICED_CREATURE]);
    let deck = [
        (6, TEMPLE.name),
        (6, SPAWNER.name),
        (6, CONSTRUCT.name),
        (1, PRICED_CREATURE.name),
    ];
    for (cards, deck) in [(&CARDS, DECK), (&SOURCES, &deck[..])] {
        let mut g = Game::with(cards, deck, Profile::EXACT);
        let temple = g.give(g.me, TEMPLE.name, Zone::Battlefield);
        let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
        let construct = g.give(g.me, CONSTRUCT.name, Zone::Hand);
        assert_eq!(pays_casting(&mut g, generic(2), eldrazi), Ok(true));
        assert_eq!(pays_casting(&mut g, generic(3), eldrazi), Ok(false));
        assert_eq!(pays_casting(&mut g, generic(2), construct), Ok(false));
        assert_eq!(pays_casting(&mut g, generic(1), construct), Ok(true));

        g.pick(cast(eldrazi));
        finish_payment(&mut g);
        assert_eq!(g.s.object(eldrazi).zone(), Zone::Stack);
        assert!(g.s.object(temple).is_tapped());
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
        assert!(g.s.player(g.me).remembered_mana().is_empty());
    }
}

/// A payment that spends one of the two restricted mana leaves the other floating, and it
/// keeps its restriction (CR 106.6).
#[test]
fn the_unspent_unit_floats_with_its_restriction() {
    let mut g = game();
    let pair = g.give(g.me, PAIR.name, Zone::Battlefield);
    let scion = g.give(g.me, SCION.name, Zone::Hand);
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
    let construct = g.give(g.me, CONSTRUCT.name, Zone::Hand);
    g.pick(cast(scion));
    finish_payment(&mut g);
    assert_eq!(g.s.object(scion).zone(), Zone::Stack);
    assert!(g.s.object(pair).is_tapped());
    assert_eq!(
        g.s.player(g.me).mana().amounts(),
        [0; 6],
        "none unrestricted"
    );
    let floating = g.s.player(g.me).remembered_mana();
    assert_eq!(floating.len(), 1);
    assert_eq!(floating[0].color, ManaColor::Colorless);
    assert_eq!(
        g.t.restriction_id(&ELDRAZI_ONLY),
        Some(floating[0].restriction)
    );
    assert_eq!(pays_casting(&mut g, generic(1), eldrazi), Ok(true));
    assert_eq!(pays_casting(&mut g, generic(1), construct), Ok(false));
}

/// Restricted mana pays for an activated ability of a colorless Eldrazi on the battlefield,
/// and not for one of an Eldrazi card in a graveyard, which is no permanent.
#[test]
fn restricted_mana_pays_for_an_ability_of_a_matching_permanent_only() {
    let mut g = game();
    let pair = g.give(g.me, PAIR.name, Zone::Battlefield);
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Battlefield);
    let life = g.s.player(g.me).life();
    let d = g.current();
    assert!(super::cast::index_of(&d, activate(eldrazi, 0)).is_some());
    g.pick(activate(eldrazi, 0));
    finish_payment(&mut g);
    assert!(g.s.object(pair).is_tapped());
    assert!(g.s.player(g.me).remembered_mana().is_empty());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);

    let mut g = game();
    g.give(g.me, PAIR.name, Zone::Battlefield);
    let buried = g.give(g.me, SPAWNER.name, Zone::Graveyard);
    let d = g.current();
    assert!(super::cast::index_of(&d, activate(buried, 1)).is_none());
    let paying = Paying::activating(&g.s, &g.t, buried, Keyworded::No);
    assert_eq!(
        mana::payable(&g.s, &g.t, g.me, generic(2), Bitboard::EMPTY, paying),
        Ok(false)
    );
    // Unrestricted mana pays for it.
    g.s.add_mana(g.me, None, ManaColor::Colorless, 2).unwrap();
    let d = g.current();
    assert!(super::cast::index_of(&d, activate(buried, 1)).is_some());
}

/// Mana for "an ability of an Eldrazi source" pays for the ability of an Eldrazi card in a
/// graveyard as well as a permanent's, because a source need not be a permanent (CR 113.7), and
/// for no spell.
#[test]
fn mana_for_a_source_pays_for_its_ability_in_any_zone() {
    for (zone, ability) in [(Zone::Battlefield, 0), (Zone::Graveyard, 1)] {
        let mut g = game();
        let land = g.give(g.me, SOURCES.name, Zone::Battlefield);
        let eldrazi = g.give(g.me, SPAWNER.name, zone);
        let spell = g.give(g.me, SPAWNER.name, Zone::Hand);
        let life = g.s.player(g.me).life();
        assert_eq!(pays_casting(&mut g, generic(2), spell), Ok(false));
        g.pick(activate(eldrazi, ability));
        finish_payment(&mut g);
        assert!(g.s.object(land).is_tapped());
        assert!(g.s.player(g.me).remembered_mana().is_empty());
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), life + 1);
    }
}

/// Restricted mana that becomes another color instead of being lost keeps its restriction, as
/// Ozai, the Phoenix King's ruling says: "those restrictions or riders will remain associated
/// with that mana when it becomes red."
#[test]
fn restricted_mana_that_changes_color_keeps_its_restriction() {
    let mut g = game();
    g.give(g.me, PAIR.name, Zone::Battlefield);
    let scion = g.give(g.me, SCION.name, Zone::Hand);
    g.pick(cast(scion));
    finish_payment(&mut g);
    let before = g.s.player(g.me).remembered_mana()[0];
    let red = vellum_card::PlayerRules::unspent_mana_becomes(ManaColor::Red).unspent_mana();
    g.s.empty_mana_pools_under(Keeps::default(), |_| red)
        .unwrap();
    let after = g.s.player(g.me).remembered_mana();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].color, ManaColor::Red);
    assert_eq!(after[0].restriction, before.restriction);
    g.s.empty_mana_pools_under(Keeps::default(), |_| vellum_card::UnspentMana::default())
        .unwrap();
    assert!(g.s.player(g.me).remembered_mana().is_empty());
}

/// A card with devoid is colorless, and a colorless card an effect makes blue is colored.
#[test]
fn colorless_reads_colors_after_devoid_and_color_effects() {
    let passes =
        |g: &Game, filter: Filter, slot: Slot| filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE);
    let mut g = game();
    let devoid = g.give(g.me, SPAWNER.name, Zone::Battlefield);
    let in_hand = g.give(g.me, SPAWNER.name, Zone::Hand);
    let construct = g.give(g.me, CONSTRUCT.name, Zone::Battlefield);
    g.current();
    for slot in [devoid, in_hand, construct] {
        assert!(passes(&g, Filter::Colorless, slot));
        assert!(!passes(&g, Filter::Colored, slot));
    }
    g.give(g.me, PAINT.name, Zone::Battlefield);
    g.current();
    assert!(!passes(&g, Filter::Colorless, construct));
    assert!(passes(&g, Filter::Colored, construct));
    assert!(passes(&g, Filter::Colorless, devoid));
}

/// A [`Small`](crate::facade::layout::Small) payment holds four sources of restricted mana: a fifth
/// is [`Full`], and the game goes on in [`Large`], where the five pay.
#[test]
fn a_fifth_restricted_source_is_full_in_small_and_pays_in_large() {
    let mut g = game();
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
    for _ in 0..4 {
        g.give(g.me, PAIR.name, Zone::Battlefield);
    }
    assert_eq!(pays_casting(&mut g, generic(8), eldrazi), Ok(true));
    g.give(g.me, PAIR.name, Zone::Battlefield);
    assert_eq!(
        pays_casting(&mut g, generic(10), eldrazi),
        Err(Full::here())
    );
    // A spell whose payability the `Small` game could not compute makes the decision `Full`, so
    // the game widens before it offers the spell.
    assert!(crate::facade::engine::decision(&g.s, &g.t, &mut g.x.events).is_err());

    let large = g.s.widen();
    let slot: <Large as Layout>::Slot = SlotId::to(eldrazi).unwrap();
    let paying = Paying::casting(&large, &g.t, slot, FaceIx::FRONT);
    let none = Bitboard::EMPTY;
    assert_eq!(
        mana::payable(&large, &g.t, g.me, generic(10), none, paying),
        Ok(true)
    );
    assert_eq!(
        mana::payable(&large, &g.t, g.me, generic(11), none, paying),
        Ok(false)
    );
}

/// "{T}: Add {C}."
static ROCK: CardDef = vellum_card::card(
    "Test Rock",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: COLORLESS,
        amount: 1,
    })])],
);

/// An enchantment that grants every artifact "{T}: Add {C}{C}. Spend this mana only to cast
/// colorless Eldrazi spells or activate abilities of colorless Eldrazi."
static HERALD: CardDef = vellum_card::card(
    "Test Herald",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT),
            },
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::tap_for_mana(ManaSet {
            colors: COLORLESS,
            amount: 2,
        })
        .spent_only(&ELDRAZI_ONLY)])],
);

static GRANTED: CardTable = CardTable::new(&[&ROCK, &HERALD, &SPAWNER, &CONSTRUCT]);
static GRANTED_PRICED: CardTable =
    CardTable::new(&[&ROCK, &HERALD, &SPAWNER, &CONSTRUCT, &PRICED_CREATURE]);

const GRANTED_DECK: &Decklist = &[
    (6, "Test Rock"),
    (4, "Test Herald"),
    (4, "Test Devoid Eldrazi"),
    (4, "Test Construct"),
];

/// A restricted mana ability that a continuous effect grants pays only what its restriction
/// accepts, and shares one tap with the permanent's own mana ability. Two sources with both stay
/// apart, two such grants to one source are still one tap, and the mana is gone with the grant.
/// The sequence search of a game with a priced mana ability agrees.
#[test]
fn granted_restricted_mana_pays_what_its_restriction_accepts() {
    let priced = [GRANTED_DECK, &[(1, PRICED_CREATURE.name)]].concat();
    for (cards, deck) in [(&GRANTED, GRANTED_DECK), (&GRANTED_PRICED, &priced[..])] {
        let mut g = Game::with(cards, deck, Profile::EXACT);
        let first = g.give(g.me, ROCK.name, Zone::Battlefield);
        let second = g.give(g.me, ROCK.name, Zone::Battlefield);
        let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
        let construct = g.give(g.me, CONSTRUCT.name, Zone::Hand);
        assert_eq!(pays_casting(&mut g, generic(3), eldrazi), Ok(false));

        g.give(g.me, HERALD.name, Zone::Battlefield);
        assert_eq!(pays_casting(&mut g, generic(4), eldrazi), Ok(true));
        assert_eq!(pays_casting(&mut g, generic(5), eldrazi), Ok(false));
        assert_eq!(pays_casting(&mut g, generic(2), construct), Ok(true));
        assert_eq!(pays_casting(&mut g, generic(3), construct), Ok(false));

        g.give(g.me, HERALD.name, Zone::Battlefield);
        assert_eq!(pays_casting(&mut g, generic(4), eldrazi), Ok(true));
        assert_eq!(pays_casting(&mut g, generic(5), eldrazi), Ok(false));

        g.pick(cast(construct));
        finish_payment(&mut g);
        assert_eq!(g.s.object(construct).zone(), Zone::Stack);
        assert!(g.s.object(first).is_tapped() && g.s.object(second).is_tapped());
        assert!(g.s.player(g.me).remembered_mana().is_empty());
    }
}

/// A permanent with no mana ability of its own taps for the restricted mana it is granted, and
/// what the payment leaves keeps the restriction.
#[test]
fn a_permanent_with_no_mana_ability_taps_for_granted_restricted_mana() {
    let mut g = Game::with(&GRANTED, GRANTED_DECK, Profile::EXACT);
    let source = g.give(g.me, CONSTRUCT.name, Zone::Battlefield);
    let eldrazi = g.give(g.me, SPAWNER.name, Zone::Hand);
    let construct = g.give(g.me, CONSTRUCT.name, Zone::Hand);
    assert_eq!(pays_casting(&mut g, generic(1), eldrazi), Ok(false));
    g.give(g.me, HERALD.name, Zone::Battlefield);
    assert_eq!(pays_casting(&mut g, generic(2), eldrazi), Ok(true));
    assert_eq!(pays_casting(&mut g, generic(1), construct), Ok(false));
    assert!(!g.offers_cast(construct));
    g.pick(cast(eldrazi));
    finish_payment(&mut g);
    assert_eq!(g.s.object(eldrazi).zone(), Zone::Stack);
    assert!(g.s.object(source).is_tapped());
    assert!(g.s.player(g.me).remembered_mana().is_empty());
}

/// "{T}, Sacrifice this artifact: Add one mana of any color."
static PETAL: CardDef = vellum_card::card(
    "Test Petal",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])],
);

/// An enchantment that grants every artifact "{T}: Add {U}. Spend this mana only to cast
/// colorless Eldrazi spells or activate abilities of colorless Eldrazi."
static BLUE_HERALD: CardDef = vellum_card::card(
    "Test Blue Herald",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT),
            },
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ELDRAZI_ONLY)])],
);

/// A colorless Eldrazi costing {U}{R}.
static DEVOID_PAIR: CardDef = vellum_card::card(
    "Test Two-Color Eldrazi",
    &[Face {
        types: Types::CREATURE,
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[Subtype::Eldrazi])),
        keywords: Keywords::DEVOID,
        colors: Colors::BLUE.union(Colors::RED),
        cost: vellum_card::mana("{U}{R}"),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static PETALS: CardTable = CardTable::new(&[&PETAL, &BLUE_HERALD, &DEVOID_PAIR]);

/// Two Petals, each of which may also tap for restricted blue mana, and a {U}{R} Eldrazi in hand.
fn petals(profile: Profile) -> (Game, [Slot; 2], Slot) {
    let deck = [
        (6, PETAL.name),
        (2, BLUE_HERALD.name),
        (4, DEVOID_PAIR.name),
    ];
    let mut g = Game::with(&PETALS, &deck, profile);
    g.give(g.me, BLUE_HERALD.name, Zone::Battlefield);
    let petals = [PETAL.name; 2].map(|name| g.give(g.me, name, Zone::Battlefield));
    let eldrazi = g.give(g.me, DEVOID_PAIR.name, Zone::Hand);
    (g, petals, eldrazi)
}

/// How many of `petals` are on the battlefield, tapped, and in the graveyard.
fn spent(g: &Game, petals: [Slot; 2]) -> (usize, usize) {
    let is = |test: &dyn Fn(Slot) -> bool| petals.into_iter().filter(|&p| test(p)).count();
    (
        is(&|p| g.s.object(p).zone() == Zone::Battlefield && g.s.object(p).is_tapped()),
        is(&|p| g.s.object(p).zone() == Zone::Graveyard),
    )
}

/// Each Petal makes one mana, by its own ability that sacrifices it or by the restricted one it
/// is granted: a payment that needs one of each uses two Petals, never one twice.
#[test]
fn a_petal_is_tapped_for_granted_mana_or_sacrificed_and_never_both() {
    let (mut g, both, eldrazi) = petals(Profile::EXACT);
    assert_eq!(pays_casting(&mut g, generic(2), eldrazi), Ok(true));
    assert_eq!(pays_casting(&mut g, generic(3), eldrazi), Ok(false));
    g.pick(cast(eldrazi));
    finish_payment(&mut g);
    assert_eq!(g.s.object(eldrazi).zone(), Zone::Stack);
    assert_eq!(spent(&g, both), (1, 1));
}

/// The player who pays by hand may name either ability of a Petal, for blue mana too.
#[test]
fn a_manual_payment_offers_both_abilities_of_a_petal() {
    let (mut g, [first, second], eldrazi) = petals(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    let tap = |slot| Opt::Mana {
        slot,
        color: ManaColor::Blue,
    };
    g.pick(cast(eldrazi));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ManaPayment);
    for petal in [first, second] {
        assert!(super::cast::index_of(&d, tap(petal)).is_some());
        assert!(super::cast::index_of(&d, activate(petal, 0)).is_some());
    }
    // The second Petal is then the one way to pay {R}, so nothing more is asked.
    g.pick(tap(first));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(eldrazi).zone(), Zone::Stack);
    assert_eq!(spent(&g, [first, second]), (1, 1));
}

/// At priority, a Petal's {U} is its granted ability's, which keeps the Petal, and sacrificing it
/// is an option of its own.
#[test]
fn a_petal_taps_for_granted_mana_at_priority() {
    let (mut g, both, _) = petals(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    g.s.set_profile(Profile {
        full_control: crate::facade::PlayerSet::only(g.me),
        taps_mana: crate::facade::PlayerSet::only(g.me),
        ..g.s.profile()
    });
    let d = g.current();
    let offered = |opt| super::cast::index_of(&d, opt).is_some();
    let named = |color| Opt::Mana {
        slot: both[0],
        color,
    };
    assert!(offered(activate(both[0], 0)));
    assert!(!offered(named(ManaColor::Red)));
    g.pick(named(ManaColor::Blue));
    assert_eq!(spent(&g, both), (1, 0));
    assert_eq!(g.s.player(g.me).remembered_mana().len(), 1);
}

/// "{T}: Add {U}. Spend this mana only to cast colorless Eldrazi spells or activate abilities of
/// colorless Eldrazi."
static BLUE_ROCK: CardDef = vellum_card::card(
    "Test Blue Rock",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ELDRAZI_ONLY)])],
);

/// An enchantment that grants every artifact "{T}, Sacrifice this artifact: Add one mana of any
/// color."
static TREASURER: CardDef = vellum_card::card(
    "Test Treasurer",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT),
            },
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::any_color(1),
        )])],
);

static TREASURES: CardTable = CardTable::new(&[&BLUE_ROCK, &TREASURER, &DEVOID_PAIR]);

/// The Petals the other way round: the restricted ability is the artifact's own and the sacrifice
/// is granted, as a creature with restricted mana that returns as a Treasure has them. Choosing
/// {U} at priority taps it and keeps it, and one payment never uses it twice.
#[test]
fn an_artifact_granted_a_sacrifice_for_mana_still_taps_for_its_own_restricted_mana() {
    let start = |profile| {
        let deck = [
            (6, BLUE_ROCK.name),
            (2, TREASURER.name),
            (4, DEVOID_PAIR.name),
        ];
        let mut g = Game::with(&TREASURES, &deck, profile);
        g.give(g.me, TREASURER.name, Zone::Battlefield);
        let rocks = [BLUE_ROCK.name; 2].map(|name| g.give(g.me, name, Zone::Battlefield));
        let eldrazi = g.give(g.me, DEVOID_PAIR.name, Zone::Hand);
        (g, rocks, eldrazi)
    };
    let (mut g, both, eldrazi) = start(Profile::EXACT);
    assert_eq!(pays_casting(&mut g, generic(2), eldrazi), Ok(true));
    assert_eq!(pays_casting(&mut g, generic(3), eldrazi), Ok(false));
    g.pick(cast(eldrazi));
    finish_payment(&mut g);
    assert_eq!(spent(&g, both), (1, 1));

    let (mut g, both, _) = start(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    g.s.set_profile(Profile {
        full_control: crate::facade::PlayerSet::only(g.me),
        taps_mana: crate::facade::PlayerSet::only(g.me),
        ..g.s.profile()
    });
    let d = g.current();
    let named = |color| Opt::Mana {
        slot: both[0],
        color,
    };
    let sacrifice = Opt::Activate {
        slot: both[0],
        ability: ObjectAbility::Granted(0),
    };
    assert!(super::cast::index_of(&d, sacrifice).is_some());
    assert!(super::cast::index_of(&d, named(ManaColor::Red)).is_none());
    g.pick(named(ManaColor::Blue));
    assert_eq!(spent(&g, both), (1, 0));
    assert_eq!(g.s.player(g.me).remembered_mana().len(), 1);
}
