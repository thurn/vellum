//! Restricted mana that pays for everything but the spells its restriction rejects, as a
//! Powerstone token's "This mana can't be spent to cast a nonartifact spell." does
//! ([CR 106.6]): "Some spells or abilities that produce mana restrict how that mana can be
//! spent". Its mana pays for an artifact spell, for an activated ability of a permanent or of a
//! card in a graveyard, and for a cost no spell has, but never for a nonartifact spell.
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{AbilityIx, AlsoPays, ManaCost, ManaRestriction, ObjectAbility};

use super::cast::{Game, cast};
use super::outlet_payment::PRICED_CREATURE;
use crate::facade::card::{
    Ability, CardDef, Cost, Face, FaceIx, Keywords, ManaColor, ManaSet, Types,
};
use crate::facade::decision::DecisionKind;
use crate::facade::filter::Filter;
use crate::facade::fixed::Full;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Keyworded, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{Bitboard, CardTable, Decklist, Opt, Profile};

/// "This mana can't be spent to cast a nonartifact spell."
static NO_NONARTIFACT_SPELL: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: vellum_card::ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

/// A land with "{T}: Add {C}{C}. This mana can't be spent to cast a nonartifact spell.": two
/// so that one source pays a whole cost of two.
static STONE: CardDef = vellum_card::card(
    "Test Stone",
    &[Face {
        types: Types::LAND,
        ..Face::EMPTY
    }
    .abilities(
        &[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))
            .spent_only(&NO_NONARTIFACT_SPELL)],
    )],
);

/// A nonartifact creature costing {2}, with "{2}: You gain 1 life." on the battlefield and the
/// same from the graveyard.
static BEAST: CardDef = vellum_card::card(
    "Test Beast",
    &[Face {
        types: Types::CREATURE,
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

/// An artifact creature costing {2}.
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

static CARDS: CardTable = CardTable::new(&[&STONE, &BEAST, &CONSTRUCT]);

const DECK: &Decklist = &[(8, "Test Stone"), (8, "Test Beast"), (8, "Test Construct")];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Whether `g.me` can pay {2} for casting the card in `slot`.
fn pays_casting(g: &mut Game, slot: Slot) -> Result<bool, Full> {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let paying = Paying::casting(&g.s, &g.t, slot, FaceIx::FRONT);
    mana::payable(
        &g.s,
        &g.t,
        g.me,
        ManaCost::generic(2),
        Bitboard::EMPTY,
        paying,
    )
}

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(index)),
    }
}

/// Takes the only payment plan, if the payment asks for one, back to priority.
fn finish_payment(g: &mut Game) {
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
}

/// The mana casts an artifact spell and no nonartifact spell.
#[test]
fn it_casts_an_artifact_spell_and_no_nonartifact_spell() {
    let mut g = game();
    let stone = g.give(g.me, STONE.name, Zone::Battlefield);
    let beast = g.give(g.me, BEAST.name, Zone::Hand);
    let construct = g.give(g.me, CONSTRUCT.name, Zone::Hand);
    assert_eq!(pays_casting(&mut g, construct), Ok(true));
    assert_eq!(pays_casting(&mut g, beast), Ok(false));
    assert!(!g.offers_cast(beast));
    assert!(g.offers_cast(construct));
    g.pick(cast(construct));
    finish_payment(&mut g);
    assert_eq!(g.s.object(construct).zone(), Zone::Stack);
    assert!(g.s.object(stone).is_tapped());
}

/// The mana pays for an activated ability of a nonartifact permanent, and of a card in a
/// graveyard, which is no permanent.
#[test]
fn it_pays_for_an_ability_of_a_permanent_or_of_a_card_in_a_graveyard() {
    let mut g = game();
    let stone = g.give(g.me, STONE.name, Zone::Battlefield);
    let beast = g.give(g.me, BEAST.name, Zone::Battlefield);
    let life = g.s.player(g.me).life();
    let d = g.current();
    assert!(super::cast::index_of(&d, activate(beast, 0)).is_some());
    g.pick(activate(beast, 0));
    finish_payment(&mut g);
    assert!(g.s.object(stone).is_tapped());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);

    let mut g = game();
    g.give(g.me, STONE.name, Zone::Battlefield);
    let buried = g.give(g.me, BEAST.name, Zone::Graveyard);
    g.current();
    let paying = Paying::activating(&g.s, &g.t, buried, Keyworded::No);
    assert_eq!(
        mana::payable(
            &g.s,
            &g.t,
            g.me,
            ManaCost::generic(2),
            Bitboard::EMPTY,
            paying
        ),
        Ok(true)
    );
    let d = g.current();
    assert!(super::cast::index_of(&d, activate(buried, 1)).is_some());
}

/// The mana pays a cost that is no spell's, such as ward's or one an effect asks for, and no
/// more of it than it makes.
#[test]
fn it_pays_a_cost_that_is_no_spells() {
    let mut g = game();
    g.give(g.me, STONE.name, Zone::Battlefield);
    g.current();
    let none = Bitboard::EMPTY;
    assert_eq!(
        mana::payable(
            &g.s,
            &g.t,
            g.me,
            ManaCost::generic(2),
            none,
            Paying::NOTHING
        ),
        Ok(true)
    );
    assert_eq!(
        mana::payable(
            &g.s,
            &g.t,
            g.me,
            ManaCost::generic(3),
            none,
            Paying::NOTHING
        ),
        Ok(false)
    );
}

/// A priced ability elsewhere in the deck enables the sequence search. A source whose one tap
/// adds two restricted mana can cover a cost of two, and cannot cover a cost of three.
#[test]
fn a_restricted_source_is_counted_once_in_sequence_payments() {
    static CARDS: CardTable = CardTable::new(&[&STONE, &PRICED_CREATURE]);
    let deck: &Decklist = &[(8, STONE.name), (8, PRICED_CREATURE.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, STONE.name, Zone::Battlefield);
    g.current();

    let none = Bitboard::EMPTY;
    let paying = Paying::NOTHING;
    for (amount, payable) in [(2, true), (3, false)] {
        let cost = ManaCost::generic(amount);
        assert_eq!(
            mana::payable(&g.s, &g.t, g.me, cost, none, paying),
            Ok(payable)
        );
        let plans = mana::plans(
            &g.s,
            &g.t,
            &mut Sink::default(),
            g.me,
            cost,
            none,
            false,
            paying,
        )
        .unwrap();
        assert_eq!(!plans.is_empty(), payable);
    }
}

/// A nonartifact creature costing {3} with convoke.
static CONVOKER: CardDef = vellum_card::card(
    "Test Convoker",
    &[Face {
        types: Types::CREATURE,
        cost: vellum_card::mana("{3}"),
        keywords: Keywords::CONVOKE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A player with five sources of restricted mana, one more than the list of a small layout
/// holds, in a game with a priced mana ability, whose payments merge the five.
fn five_stones() -> Game {
    static CARDS: CardTable = CardTable::new(&[&STONE, &PRICED_CREATURE, &CONVOKER]);
    let deck: &Decklist = &[
        (8, STONE.name),
        (8, PRICED_CREATURE.name),
        (8, CONVOKER.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    for _ in 0..5 {
        g.give(g.me, STONE.name, Zone::Battlefield);
    }
    g.current();
    g
}

/// The funds say what the five sources pay, and never assume that they pay a cost that the
/// payment itself finds unpayable.
#[test]
fn the_funds_count_a_fifth_source_beside_a_priced_ability() {
    let g = five_stones();
    let funds = mana::Funds::of(&g.s, &g.t, g.me).unwrap();
    for (cost, payable) in [("{9}{C}", true), ("{9}{C}{C}", false), ("{W}", false)] {
        let cost = vellum_card::mana(cost);
        assert_eq!(
            funds.pays_for(&g.s, &g.t, cost, Bitboard::EMPTY, Paying::NOTHING),
            payable,
            "{cost:?}"
        );
    }
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
}

/// A convoke spell that no creature helps pay for is not offered for mana it cannot spend.
#[test]
fn a_convoke_spell_is_not_offered_for_five_sources_it_cannot_spend() {
    let mut g = five_stones();
    let spell = g.give(g.me, CONVOKER.name, Zone::Hand);
    let d = g.current();
    assert!(super::cast::index_of(&d, cast(spell)).is_none());
    crate::facade::reference::check_references(&g.s, &g.t).unwrap();
}
