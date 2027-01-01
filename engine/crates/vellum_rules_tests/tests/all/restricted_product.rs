//! Restricted mana whose kinds are chosen apart: "{T}: Add two mana in any combination of
//! colors. Spend this mana only to cast sorcery spells." Each unit has its own color and the
//! one restriction ([CR 106.6]): "Some spells or abilities that produce mana restrict how that
//! mana can be spent ... This doesn't affect the mana's type." And restricted mana whose units
//! share one chosen color: "Add two mana of any one color."
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::prelude::{creature_you_control, permanents, sequence};

use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::decision::DecisionKind;
use crate::facade::engine::decision;
use crate::facade::layout::Large;
use crate::facade::mana::{self, Paying};
use crate::facade::{CardTable, Choice, Opt, Payment, Profile, Replay, Scratch, State, apply};
use vellum_card::{
    Ability, AbilityIx, AlsoPays, CardDef, Cost, CostPart, Face, FaceIx, Filter, Keywords,
    LayerSpec, ManaChange, ManaColor, ManaRestriction, ManaSet, Modification, ObjectAbility,
    Purpose, Rider, Term, Trigger, Types, Zone, ZoneSet, mana as cost,
};

static FOR_SORCERIES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::SORCERY),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "{T}: Add one mana of any color." and "{T}: Add two mana in any combination of colors. Spend
/// this mana only to cast sorcery spells."
pub(super) static SCHOLAR: CardDef = vellum_card::definition::card(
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

/// "Creatures you control have "{T}: Add five mana in any combination of colors. Spend this mana
/// only to cast sorcery spells.""
pub(super) static LEY: CardDef = vellum_card::definition::card(
    "Test Ley",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[
            Ability::mana_of(Cost::TAP, &[Term::each_of(ManaSet::any_color(1).colors, 5)])
                .spent_only(&FOR_SORCERIES),
        ])],
);
/// It costs {0}, so that the game's first priority is not passed for want of anything to do.
const BODY: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)
};
static PLAIN: CardDef = vellum_card::definition::card("Test Plain", &[BODY]);
pub(super) static ELF: CardDef = vellum_card::definition::card(
    "Test Elf",
    &[BODY.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
/// "{T}, Sacrifice this creature: Add one mana of any color."
static HOARD: CardDef = vellum_card::definition::card(
    "Test Hoard",
    &[BODY.abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])],
);
/// A sorcery for one mana of each color.
static FIVE_COLORS: CardDef = vellum_card::definition::card(
    "Test Five Colors",
    &[Face {
        cost: cost("{W}{U}{B}{R}{G}"),
        ..spell(Types::SORCERY)
    }],
);
static SIX: CardDef = vellum_card::definition::card(
    "Test Six",
    &[Face {
        cost: cost("{5}{G}"),
        ..spell(Types::SORCERY)
    }],
);

fn granted_game(payment: Payment) -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LEY,
        &PLAIN,
        &ELF,
        &HOARD,
        &SORCERY,
        &ARTIFACT,
        &FIVE_COLORS,
        &SIX,
    ]);
    Game::with(
        &CARDS,
        &[
            (6, LEY.name),
            (6, PLAIN.name),
            (6, ELF.name),
            (6, HOARD.name),
            (6, SORCERY.name),
            (6, ARTIFACT.name),
            (6, FIVE_COLORS.name),
            (6, SIX.name),
        ],
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

/// The granted mana pays for a spell its restriction accepts and for no other, whatever mana
/// ability the creature has of its own, and one tap makes five mana and no more.
#[test]
fn a_granted_product_pays_for_an_accepted_spell_and_for_no_other() {
    for creature in [&PLAIN, &ELF, &HOARD] {
        let mut g = granted_game(Payment::KeepMostPayable);
        g.give(g.me, creature.name, Zone::Battlefield);
        let spells = [&SORCERY, &FIVE_COLORS, &ARTIFACT, &SIX]
            .map(|card| (card.name, g.give(g.me, card.name, Zone::Hand)));
        for (name, slot) in spells {
            g.current();
            assert!(!g.offers_cast(slot), "{name} without the effect");
        }
        g.give(g.me, LEY.name, Zone::Battlefield);
        for ((name, slot), pays) in spells.into_iter().zip([true, true, false, false]) {
            g.current();
            assert_eq!(g.offers_cast(slot), pays, "{name} by {}", creature.name);
        }
        crate::facade::reference::check_references(&g.s, &g.t).unwrap();
    }
}

/// An opponent's creature is given nothing, and a second creature adds five more.
#[test]
fn a_granted_product_is_its_controllers_alone() {
    let mut g = granted_game(Payment::KeepMostPayable);
    g.give(g.me, LEY.name, Zone::Battlefield);
    g.give(g.them, PLAIN.name, Zone::Battlefield);
    let six = g.give(g.me, SIX.name, Zone::Hand);
    for pays in [false, false, true] {
        g.current();
        assert_eq!(g.offers_cast(six), pays);
        g.give(g.me, PLAIN.name, Zone::Battlefield);
    }
}

/// Answers the open decision with `choice` in a [`Large`] copy of the game, as a game whose pool outgrows the
/// five restricted mana of [`crate::facade::layout::Small`] does.
fn choose_in_large(g: &Game, choice: Choice) -> (State<Large>, Scratch<Large>) {
    let mut wide = g.s.widen();
    let mut scratch = Scratch::<Large>::new();
    apply(&mut wide, &g.t, &mut scratch, &mut Replay, choice);
    (wide, scratch)
}

/// Paying with it taps the creature and never sacrifices it. The mana that the payment leaves
/// keeps its restriction.
#[test]
fn a_payment_taps_the_creature_for_the_granted_product() {
    let mut g = granted_game(Payment::KeepMostPayable);
    g.give(g.me, LEY.name, Zone::Battlefield);
    g.give(g.me, HOARD.name, Zone::Battlefield);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Hand);
    let choice = index_of(&g.current(), cast(sorcery)).unwrap();
    let (mut wide, mut scratch) = choose_in_large(&g, choice);
    loop {
        let d = decision(&wide, &g.t, &mut scratch.events).unwrap();
        if d.kind == DecisionKind::Priority {
            break;
        }
        apply(&mut wide, &g.t, &mut scratch, &mut Replay, Choice(0));
    }
    assert_eq!(wide.stack().len(), 1);
    let creatures = wide.battlefield().iter().filter(|&&slot| {
        wide.definition_name(&g.t, slot) == HOARD.name && wide.object(slot).is_tapped()
    });
    assert_eq!(creatures.count(), 1);
    assert!(
        ManaColor::ALL
            .iter()
            .all(|&color| wide.player(g.me).mana()[color] == 0)
    );
    let floating = wide.player(g.me).remembered_mana();
    assert_eq!(floating.len(), 3);
    for mana in floating {
        assert_eq!(g.t.restriction_id(&FOR_SORCERIES), Some(mana.restriction));
    }
}

/// At priority the creature's controller chooses the color of each of the five mana.
#[test]
fn a_granted_product_is_floated_unit_by_unit() {
    let mut g = granted_game(Payment::Manual);
    g.give(g.me, LEY.name, Zone::Battlefield);
    let creature = g.give(g.me, PLAIN.name, Zone::Battlefield);
    g.give(g.me, FIVE_COLORS.name, Zone::Hand);
    g.give(g.me, ARTIFACT.name, Zone::Hand);
    g.pick(Opt::Activate {
        slot: creature,
        ability: ObjectAbility::Granted(0),
    });
    let first = [
        ManaColor::Green,
        ManaColor::White,
        ManaColor::Red,
        ManaColor::Blue,
    ];
    for color in first {
        assert_eq!(g.current().prompt.purpose, Purpose::ManaColor);
        g.pick(Opt::Number(color.index() as u8));
    }
    let last = Opt::Number(ManaColor::Black.index() as u8);
    let choice = index_of(&g.current(), last).unwrap();
    let (mut wide, mut scratch) = choose_in_large(&g, choice);
    let floating = wide.player(g.me).remembered_mana();
    assert_eq!(
        floating.iter().map(|m| m.color).collect::<Vec<_>>(),
        [&first[..], &[ManaColor::Black]].concat()
    );
    crate::facade::continuous::layers::refresh(&mut wide, &g.t, &mut scratch.events).unwrap();
    let d = decision(&wide, &g.t, &mut scratch.events).unwrap();
    let offered: Vec<_> = (d.candidates.options())
        .filter_map(|opt| match opt {
            Opt::Cast { slot, .. } => Some(wide.definition_name(&g.t, slot)),
            _ => None,
        })
        .collect();
    assert_eq!(offered, [FIVE_COLORS.name], "the artifact is refused");
}

/// Mana that pays anything and does something more on a creature spell.
static RIDING: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::Types(Types::CREATURE),
        ability: AbilityIx::new(1),
    }),
};

const fn face(abilities: &'static [Ability]) -> [Face; 1] {
    [Face {
        types: Types::ARTIFACT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }]
}

static ORB_ABILITIES: &[Ability] = &[
    Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&RIDING),
    Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[])),
];
static RED_ABILITIES: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))];
static GREEN_ABILITIES: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))];
static BLACK_ABILITIES: &[Ability] = &[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))];
static ORB_FACE: [Face; 1] = face(ORB_ABILITIES);
static RED_FACE: [Face; 1] = face(RED_ABILITIES);
static GREEN_FACE: [Face; 1] = face(GREEN_ABILITIES);
static BLACK_FACE: [Face; 1] = face(BLACK_ABILITIES);
static HYBRID_FACE: [Face; 1] = [Face {
    types: Types::SORCERY,
    cost: cost("{G/W}{G/U}{B/G}{R/G}"),
    has_mana_cost: true,
    ..Face::EMPTY
}];
static HYBRID: CardDef = vellum_card::definition::card("Test Hybrid", &HYBRID_FACE);
/// Never on the battlefield: a mana ability with a price in the card list.
static PRICED_ABILITIES: &[Ability] = &[Ability::mana(
    Cost::mana(cost("{1}")),
    ManaSet::one(ManaColor::Black),
)];
static PRICED_FACE: [Face; 1] = face(PRICED_ABILITIES);
static PRICED: CardDef = vellum_card::definition::card("Test Priced", &PRICED_FACE);
static ORB: CardDef = vellum_card::definition::card("Test Orb", &ORB_FACE);
static RED: CardDef = vellum_card::definition::card("Test Red", &RED_FACE);
static GREEN: CardDef = vellum_card::definition::card("Test Green", &GREEN_FACE);
static BLACK: CardDef = vellum_card::definition::card("Test Black", &BLACK_FACE);

#[test]
fn plans_pay_hybrid_symbols_with_mana_that_has_a_rider() {
    static CARDS: CardTable = CardTable::new(&[&ORB, &RED, &GREEN, &BLACK, &PRICED, &HYBRID]);
    let mut g = Game::with(
        &CARDS,
        &[
            (10, ORB.name),
            (10, RED.name),
            (10, GREEN.name),
            (10, BLACK.name),
            (1, PRICED.name),
            (1, HYBRID.name),
        ],
        Profile {
            payment: Payment::KeepMostPayable,
            ..Profile::EXACT
        },
    );
    for name in [
        RED.name, RED.name, GREEN.name, ORB.name, RED.name, BLACK.name,
    ] {
        g.give(g.me, name, Zone::Battlefield);
    }
    let spell = g.give(g.me, HYBRID.name, Zone::Hand);
    g.current();
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    let tapped =
        g.s.battlefield()
            .iter()
            .filter(|&&p| g.s.object(p).is_tapped());
    assert_eq!(tapped.count(), 4);
}
