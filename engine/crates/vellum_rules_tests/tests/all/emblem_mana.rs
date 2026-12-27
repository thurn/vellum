//! An emblem that gives lands a mana ability: "Swamps you control have '{T}: Add {B}{B}{B}{B}.'"
//! ([CR 114.4]): "Abilities of emblems function in the command zone."
//!
//! [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144

use vellum_card::effect::build::{get_emblem, you};
use vellum_card::prelude::{creature_you_control, permanents};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Face, Filter, LayerSpec, ManaColor, ManaSet, Modification,
    Objects, Players, Subtype, SubtypeWords, Subtypes, Trigger, Types, Zone, definition::card,
    mana as cost,
};
use vellum_kernel::format::Format;
use vellum_kernel::static_ability::Unapplied;
use vellum_kernel::table::TableError;

use super::cast::{Game, cast};
use super::events::{put, resolve_all};
use crate::facade::ids::Slot;
use crate::facade::reference::check_references;
use crate::facade::{CardTable, GameTable, Opt, Payment, Profile};

const SWAMPS_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Swamp)),
    Filter::Whose(&Players::You),
]));

/// An emblem with "Swamps you control have '{T}: Add {B}{B}{B}{B}.'"
static EMBLEM: CardDef = card(
    "Test Mana Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: SWAMPS_YOU_CONTROL,
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Black, 4))])],
);

/// "When this enters, you get" the emblem.
static GIVER: CardDef = card(
    "Test Giver",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&get_emblem(you(), &EMBLEM))])],
)
.creating(&[&EMBLEM]);

/// A Swamp with the mana ability of its land type alone (see CR 305.6).
static SWAMP: CardDef = card(
    "Test Swamp",
    &[Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Swamp])),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))],
        ..Face::EMPTY
    }],
);

/// A spell ability that does nothing.
const NOTHING: &[Ability] = &[Ability::spell().effect(&vellum_card::Effect::NOTHING)];

const fn sorcery(cost: vellum_card::ManaCost) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        abilities: NOTHING,
        ..Face::EMPTY
    }
}

static ONE: CardDef = card("Test One", &[sorcery(cost("{B}"))]);
static FOUR: CardDef = card("Test Four", &[sorcery(cost("{B}{B}{B}{B}"))]);
static FIVE: CardDef = card("Test Five", &[sorcery(cost("{4}{B}"))]);
static EIGHT: CardDef = card("Test Eight", &[sorcery(cost("{4}{B}{B}{B}{B}"))]);
static NINE: CardDef = card("Test Nine", &[sorcery(cost("{8}{B}"))]);

static CARDS: CardTable = CardTable::new(&[&GIVER, &SWAMP, &ONE, &FOUR, &FIVE, &EIGHT, &NINE]);

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        &[
            (4, GIVER.name),
            (12, SWAMP.name),
            (4, ONE.name),
            (4, FOUR.name),
            (4, FIVE.name),
            (4, EIGHT.name),
            (4, NINE.name),
        ],
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

/// The starting player gets the emblem.
fn gets_emblem(g: &mut Game) {
    put(&g.t, &mut g.s, &mut g.x, g.me, GIVER.name);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    // With nothing to do, the players may have passed into another turn.
    g.main(g.me);
}

/// Which of the spells the starting player can cast.
fn castable(g: &mut Game, spells: &[Slot]) -> Vec<bool> {
    g.current();
    check_references(&g.s, &g.t).unwrap();
    spells.iter().map(|&spell| g.offers_cast(spell)).collect()
}

/// Under the emblem one Swamp pays {B}{B}{B}{B} and no more, since its two mana abilities both tap
/// it, and two Swamps pay eight. A second emblem gives a second such ability, which adds nothing to
/// one tap.
#[test]
fn a_swamp_makes_four_black_under_the_emblem() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, SWAMP.name, Zone::Battlefield);
    let spells = [&ONE, &FOUR, &FIVE, &EIGHT, &NINE].map(|c| g.give(g.me, c.name, Zone::Hand));
    assert_eq!(
        castable(&mut g, &spells),
        [true, false, false, false, false]
    );
    gets_emblem(&mut g);
    assert_eq!(castable(&mut g, &spells), [true, true, false, false, false]);
    gets_emblem(&mut g);
    assert_eq!(castable(&mut g, &spells), [true, true, false, false, false]);
    g.give(g.me, SWAMP.name, Zone::Battlefield);
    assert_eq!(castable(&mut g, &spells), [true, true, true, true, false]);
}

/// Casting {B}{B}{B}{B} taps the one Swamp and leaves nothing in the pool.
#[test]
fn casting_taps_the_swamp_for_the_granted_mana() {
    let mut g = game(Payment::Greedy);
    let swamp = g.give(g.me, SWAMP.name, Zone::Battlefield);
    gets_emblem(&mut g);
    let four = g.give(g.me, FOUR.name, Zone::Hand);
    g.pick(cast(four));
    if g.current().kind == crate::facade::DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    assert_eq!(g.s.object(four).zone(), Zone::Stack);
    assert!(g.s.object(swamp).is_tapped());
    assert_eq!(g.s.player(g.me).unspent_mana(), 0);
}

/// The opponent's Swamps are given nothing, and the emblem's holder keeps it once the permanent
/// that gave it is gone.
#[test]
fn the_emblem_is_its_holders_alone_and_outlives_its_giver() {
    let mut g = game(Payment::KeepMostPayable);
    gets_emblem(&mut g);
    let theirs = g.give(g.them, SWAMP.name, Zone::Battlefield);
    let mine = g.give(g.me, SWAMP.name, Zone::Battlefield);
    let giver = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == GIVER.name)
        .unwrap();
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        giver,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    let four = g.give(g.me, FOUR.name, Zone::Hand);
    assert_eq!(castable(&mut g, &[four]), [true]);
    assert_eq!(g.s.abilities(&g.t, mine).count(), 2);
    assert_eq!(g.s.abilities(&g.t, theirs).count(), 1);
}

/// The table still refuses an emblem that gives a mana ability with another cost than {T}.
#[test]
fn an_emblem_giving_a_priced_mana_ability_is_refused() {
    static PRICED: CardDef = card(
        "Test Priced Emblem",
        &[Face::EMPTY
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: permanents(creature_you_control()),
                condition: None,
                modifications: &[Modification::grant(0)],
            })])
            .grants(&[Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
                ManaSet::any_color(1),
            )])],
    );
    static GIVES_IT: CardDef = card(
        "Test Priced Giver",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::triggered(&Trigger::ENTERS).effect(&get_emblem(you(), &PRICED))
        ])],
    )
    .creating(&[&PRICED]);
    static TABLE: CardTable = CardTable::new(&[&GIVES_IT, &SWAMP]);
    let table = GameTable::new(
        Format::CONSTRUCTED,
        &TABLE,
        [&[(1, GIVES_IT.name)], &[(1, SWAMP.name)]],
    );
    assert_eq!(
        table.err(),
        Some(TableError::Static {
            card: PRICED.name,
            unapplied: Unapplied::EmblemModification
        })
    );
}
