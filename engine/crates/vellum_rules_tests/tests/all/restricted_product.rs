//! Restricted mana whose kinds are chosen apart: "{T}: Add two mana in any combination of
//! colors. Spend this mana only to cast sorcery spells." Each unit has its own color and the
//! one restriction ([CR 106.6]): "Some spells or abilities that produce mana restrict how that
//! mana can be spent ... This doesn't affect the mana's type." And restricted mana whose units
//! share one chosen color: "Add two mana of any one color."
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::decision::DecisionKind;
use crate::facade::mana::{self, Paying};
use crate::facade::{CardTable, Opt, Payment, Profile};
use vellum_card::{
    Ability, AbilityIx, AlsoPays, CardDef, Cost, Face, FaceIx, Filter, Keywords, ManaChange,
    ManaColor, ManaRestriction, ManaSet, ObjectAbility, Purpose, Term, Types, Zone, ZoneSet,
    mana as cost,
};

static FOR_SORCERIES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::SORCERY),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "{T}: Add one mana of any color." and "{T}: Add two mana in any combination of colors. Spend
/// this mana only to cast sorcery spells."
static SCHOLAR: CardDef = vellum_card::definition::card(
    "Test Scholar",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::mana_of(Cost::TAP, &[Term::each_of(ManaSet::any_color(1).colors, 2)])
                .spent_only(&FOR_SORCERIES),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn spell(types: Types) -> Face {
    Face {
        types,
        cost: cost("{U}{R}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static SORCERY: CardDef = vellum_card::definition::card("Test Sorcery", &[spell(Types::SORCERY)]);
static ARTIFACT: CardDef =
    vellum_card::definition::card("Test Artifact", &[spell(Types::ARTIFACT)]);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&SCHOLAR, &SORCERY, &ARTIFACT]);
    Game::with(
        &CARDS,
        &[(20, SCHOLAR.name), (10, SORCERY.name), (10, ARTIFACT.name)],
        Profile {
            payment: Payment::Manual,
            ..Profile::EXACT
        },
    )
}

#[test]
fn two_colors_pay_for_an_accepted_spell_and_for_no_other() {
    let mut g = game();
    let scholar = g.give(g.me, SCHOLAR.name, Zone::Battlefield);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Hand);
    let artifact = g.give(g.me, ARTIFACT.name, Zone::Hand);
    g.current();
    for (card, pays) in [(sorcery, true), (artifact, false)] {
        let paying = Paying::casting(&g.s, &g.t, card, FaceIx::FRONT);
        assert_eq!(
            mana::payable(&g.s, &g.t, g.me, cost("{U}{R}"), Bitboard::EMPTY, paying),
            Ok(pays)
        );
        assert_eq!(g.offers_cast(card), pays);
    }
    assert!(!g.s.object(scholar).is_tapped());
}

#[test]
fn units_floated_at_priority_keep_their_colors_and_restriction() {
    let mut g = game();
    let scholar = g.give(g.me, SCHOLAR.name, Zone::Battlefield);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Hand);
    let artifact = g.give(g.me, ARTIFACT.name, Zone::Hand);
    let activate = |index| Opt::Activate {
        slot: scholar,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    };
    let d = g.current();
    assert!(index_of(&d, activate(0)).is_some());
    g.pick(activate(1));
    for color in [ManaColor::Red, ManaColor::Blue] {
        assert_eq!(g.current().prompt.purpose, Purpose::ManaColor);
        g.pick(Opt::Number(color.index() as u8));
    }
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    let floating = g.s.player(g.me).remembered_mana();
    assert_eq!(
        floating.iter().map(|m| m.color).collect::<Vec<_>>(),
        [ManaColor::Red, ManaColor::Blue]
    );
    for mana in floating {
        assert_eq!(g.t.restriction_id(&FOR_SORCERIES), Some(mana.restriction));
    }
    assert!(!g.offers_cast(artifact));
    assert!(g.offers_cast(sorcery));
    g.pick(cast(sorcery));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(sorcery).zone(), Zone::Stack);
    assert!(g.s.player(g.me).remembered_mana().is_empty());
}

/// "{T}: Add two mana of any one color. Spend this mana only to cast sorcery spells."
static ENGINEER: CardDef = vellum_card::definition::card(
    "Test Engineer",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&FOR_SORCERIES)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {U}{R} with convoke.
static CONVOKED: CardDef = vellum_card::definition::card(
    "Test Convoked",
    &[Face {
        keywords: Keywords::CONVOKE,
        ..spell(Types::SORCERY)
    }],
);

/// The two mana of one activation share a color, so one source never pays {U}{R}, and two do.
/// The cached funds once counted them as two mana with a color each and offered the spell.
#[test]
fn mana_of_one_color_never_pays_for_two_colors() {
    static CARDS: CardTable = CardTable::new(&[&ENGINEER, &SORCERY, &CONVOKED]);
    let deck = &[(20, ENGINEER.name), (10, SORCERY.name), (10, CONVOKED.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Hand);
    let convoked = g.give(g.me, CONVOKED.name, Zone::Hand);
    for pays in [false, true] {
        g.give(g.me, ENGINEER.name, Zone::Battlefield);
        g.current();
        let funds = mana::Funds::of(&g.s, &g.t, g.me).unwrap();
        for card in [sorcery, convoked] {
            let paying = Paying::casting(&g.s, &g.t, card, FaceIx::FRONT);
            let none = Bitboard::EMPTY;
            for (symbols, pays) in [("{U}{U}", true), ("{U}{R}", pays)] {
                assert_eq!(
                    funds.pays_for(&g.s, &g.t, cost(symbols), none, paying),
                    pays,
                    "{symbols}"
                );
            }
            assert_eq!(g.offers_cast(card), pays);
        }
        crate::facade::reference::check_references(&g.s, &g.t).unwrap();
    }
}

/// "{T}: Add {C}{C}. Spend this mana only to cast sorcery spells."
static TEMPLE: CardDef = vellum_card::definition::card(
    "Test Temple",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&FOR_SORCERIES)
        ],
        ..Face::EMPTY
    }],
);

/// "If a land is tapped for two or more mana, it produces {C} instead of any other type and
/// amount."
static SPHERE: CardDef = vellum_card::definition::card(
    "Test Sphere",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_change(&ManaChange::ReplaceIfAtLeast {
            tapped: Filter::Types(Types::LAND),
            min_amount: 2,
            replacement: ManaSet::one(ManaColor::Colorless),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {2} with convoke.
static GENERIC: CardDef = vellum_card::definition::card(
    "Test Generic",
    &[Face {
        cost: cost("{2}"),
        keywords: Keywords::CONVOKE,
        ..spell(Types::SORCERY)
    }],
);

/// An effect that cuts the land's two mana to one leaves a convoke spell for {2} unpayable by
/// one land. The check of convoke once counted the two mana the land's ability says.
#[test]
fn a_convoke_spell_counts_restricted_mana_as_an_effect_changes_it() {
    static CARDS: CardTable = CardTable::new(&[&TEMPLE, &SPHERE, &GENERIC]);
    let deck = &[(20, TEMPLE.name), (10, SPHERE.name), (10, GENERIC.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let spell = g.give(g.me, GENERIC.name, Zone::Hand);
    g.give(g.me, SPHERE.name, Zone::Battlefield);
    for pays in [false, true] {
        g.give(g.me, TEMPLE.name, Zone::Battlefield);
        g.current();
        assert_eq!(g.offers_cast(spell), pays);
        crate::facade::reference::check_references(&g.s, &g.t).unwrap();
    }
}
