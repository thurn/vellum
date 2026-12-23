//! Restricted mana whose kinds are chosen apart: "{T}: Add two mana in any combination of
//! colors. Spend this mana only to cast sorcery spells." Each unit has its own color and the
//! one restriction ([CR 106.6]): "Some spells or abilities that produce mana restrict how that
//! mana can be spent ... This doesn't affect the mana's type."
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::decision::DecisionKind;
use crate::facade::mana::{self, Paying};
use crate::facade::{CardTable, Opt, Payment, Profile};
use vellum_card::{
    Ability, AbilityIx, AlsoPays, CardDef, Cost, Face, FaceIx, Filter, ManaColor, ManaRestriction,
    ManaSet, ObjectAbility, Purpose, Term, Types, Zone, ZoneSet, mana as cost,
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
