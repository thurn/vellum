//! A permanent that enters only if its controller pays a cost, with test-only cards: "If this
//! artifact would enter, you may discard a land card instead. If you do, put this artifact
//! onto the battlefield. If you don't, put it into its owner's graveyard." One that is not paid
//! for never enters, so nothing sees it enter.

use vellum_card::effect::build::{
    gain_life, onto_battlefield_under, return_to_battlefield, target, you,
};
use vellum_card::{
    Amount, Comparison, Condition, CounterKind, Effect, Objects, Part, Players, Trigger,
};

use super::cast::{Game, cast, index_of};
use super::{DUAL, LAND};
use crate::facade::card::{
    Ability, CardDef, CostPart, Face, ManaCost, Purpose, Replacement, TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{Pending, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const LANDS: Filter = Filter::Types(Types::LAND);
static DISCARD_LAND: CostPart = CostPart::discard(LANDS);
static UNTAPPED_LANDS: [Filter; 2] = [LANDS, Filter::Not(&Filter::Tapped)];
static SACRIFICE_TWO: CostPart = CostPart::sacrifice_n(Filter::All(&UNTAPPED_LANDS), 2);
static GAIN_ONE: Effect = gain_life(you(), 1);

/// "If this artifact would enter, you may discard a land card instead. If you do, put this
/// artifact onto the battlefield. If you don't, put it into its owner's graveyard. When this
/// artifact enters, you gain 1 life."
static DIAMOND: CardDef = vellum_card::card(
    "Test Diamond",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::NONE,
        abilities: &[
            Ability::replacing(&Replacement::enters_unless_you_may(&DISCARD_LAND)),
            Ability::triggered(&Trigger::ENTERS).effect(&GAIN_ONE),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If this land would enter, sacrifice two untapped lands instead. If you do, put this land
/// onto the battlefield. If you don't, put it into its owner's graveyard. When this land
/// enters, you gain 1 life."
pub(super) static VALE: CardDef = vellum_card::card(
    "Test Vale",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::replacing(&Replacement::enters_unless(&SACRIFICE_TWO)),
            Ability::triggered(&Trigger::ENTERS).effect(&GAIN_ONE),
        ],
        ..Face::EMPTY
    }],
);

/// "Return target artifact card from your graveyard to the battlefield."
static REANIMATE: CardDef = vellum_card::card(
    "Test Artifact Return",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            )])
            .effect(&return_to_battlefield(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static COPY_TARGET: Effect = Effect::CreateCopies {
    player: Players::You,
    of: target(),
    count: Amount::Fixed(1),
    except: None,
    arrival: &vellum_card::Arrival::NONE,
};

/// "Create a token that's a copy of target artifact."
static DUPLICATE: CardDef = vellum_card::card(
    "Test Artifact Copy",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )])
            .effect(&COPY_TARGET)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You may have this land enter tapped as a copy of any land card in a graveyard."
static MIMIC: CardDef = vellum_card::card(
    "Test Mimic",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::replacing(
            &Replacement::enter_tapped_as_copy_of_card(&LANDS, None),
        )],
        ..Face::EMPTY
    }],
);

/// "As this artifact enters, exile X artifact cards from your graveyard. If you can't, put this
/// artifact into its owner's graveyard instead of onto the battlefield. For each artifact card exiled
/// this way, this artifact enters with a +2/+0, +1/+1, or +0/+2 counter on it."
static STITCHED: CardDef = vellum_card::card(
    "Test Stitched",
    &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost {
            x: 1,
            ..ManaCost::NONE
        },
        abilities: &[
            Ability::replacing(&Replacement::enters_unless(
                &CostPart::exile_x_from_graveyard(Filter::Types(Types::ARTIFACT)),
            )),
            Ability::replacing(&Replacement::enters_with_chosen_counters(
                &[
                    CounterKind::PlusTwoPlusZero,
                    CounterKind::PlusOne,
                    CounterKind::PlusZeroPlusTwo,
                ],
                &Amount::X,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static YOUR_LANDS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ControllerOf(Objects::This),
    filter: LANDS,
};
static THEIR_LANDS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::You,
    filter: LANDS,
};

/// "If an opponent who controls at least as many lands as you do would put a land onto the
/// battlefield, that player instead puts that land onto the battlefield then sacrifices a land of
/// their choice."
static TOLL: CardDef = vellum_card::card(
    "Test Toll",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::entering_costs_sacrifice(
            Players::Who(
                &Players::EachOpponent,
                &Condition::Compare(
                    Amount::Count(&THEIR_LANDS),
                    Comparison::AtLeast,
                    Amount::Count(&YOUR_LANDS),
                ),
            ),
            &LANDS,
            &LANDS,
        ))],
        ..Face::EMPTY
    }],
);

static GIVE_LAND: Effect = Effect::PutOntoBattlefield(&onto_battlefield_under(
    Objects::All {
        zone: Zone::Graveyard,
        filter: LANDS,
    },
    Players::EachOpponent,
));

/// "Put all land cards from all graveyards onto the battlefield under your opponent's control."
static GIFT: CardDef = vellum_card::card(
    "Test Land Gift",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&GIVE_LAND)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &DUAL, &DIAMOND, &VALE, &REANIMATE, &DUPLICATE, &MIMIC, &STITCHED, &TOLL, &GIFT,
]);
const DECK: &Decklist = &[
    (28, "Test Land"),
    (2, "Test Dual"),
    (4, "Test Diamond"),
    (2, "Test Vale"),
    (2, "Test Artifact Return"),
    (2, "Test Artifact Copy"),
    (1, "Test Mimic"),
    (2, "Test Stitched"),
    (2, "Test Toll"),
    (1, "Test Land Gift"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts `spell` from its controller's hand, choosing its targets if it asks, and lets both
/// players pass, so that it resolves.
fn cast_and_resolve(g: &mut Game, spell: Slot) {
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    g.pass_both();
}

/// The open decision is the yes or no of an optional discard to enter.
fn asks_whether_to_discard(g: &mut Game) {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::Discard);
    assert_eq!(d.prompt.part, Part::Whether);
}

/// The artifacts on the battlefield whose card or token is named `name`.
fn on_battlefield(g: &Game, name: &str) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&p| g.s.definition_name(&g.t, p) == name)
        .count()
}

/// Its controller discards a land card, and the artifact enters: its enters trigger sees it.
#[test]
fn a_permanent_paid_for_enters() {
    let mut g = game();
    let diamond = g.give(g.me, DIAMOND.name, Zone::Hand);
    let land = g.give(g.me, LAND.name, Zone::Hand);
    let life = g.s.player(g.me).life();
    cast_and_resolve(&mut g, diamond);
    asks_whether_to_discard(&mut g);
    assert_eq!(g.s.object(diamond).zone(), Zone::Stack, "not yet entered");
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard, "discarded");
    assert_eq!(g.s.object(diamond).zone(), Zone::Battlefield);
    g.pass_both();
    assert_eq!(
        g.s.player(g.me).life(),
        life + 1,
        "its enters trigger resolved"
    );
}

/// Declined, it goes to its owner's graveyard and never enters: no enters trigger.
#[test]
fn a_permanent_not_paid_for_goes_to_the_graveyard() {
    let mut g = game();
    let diamond = g.give(g.me, DIAMOND.name, Zone::Hand);
    let land = g.give(g.me, LAND.name, Zone::Hand);
    cast_and_resolve(&mut g, diamond);
    asks_whether_to_discard(&mut g);
    g.pick(Opt::No);
    assert_eq!(g.s.object(diamond).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(land).zone(), Zone::Hand);
    assert!(g.s.stack().is_empty(), "nothing saw it enter");
}

/// With no land card to discard, it cannot be paid for: nothing is asked, and it goes to the
/// graveyard.
#[test]
fn a_cost_that_cannot_be_paid_asks_nothing() {
    let mut g = game();
    let diamond = g.give(g.me, DIAMOND.name, Zone::Hand);
    g.give(g.me, REANIMATE.name, Zone::Hand);
    cast_and_resolve(&mut g, diamond);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(diamond).zone(), Zone::Graveyard);
    assert!(g.s.stack().is_empty(), "nothing saw it enter");
}

/// An effect that puts it onto the battlefield meets the same question, and a card not paid
/// for stays in the graveyard it was returned from.
#[test]
fn an_effect_putting_it_onto_the_battlefield_asks_too() {
    for pay in [true, false] {
        let mut g = game();
        let diamond = g.give(g.me, DIAMOND.name, Zone::Graveyard);
        let land = g.give(g.me, LAND.name, Zone::Hand);
        let spell = g.give(g.me, REANIMATE.name, Zone::Hand);
        cast_and_resolve(&mut g, spell);
        asks_whether_to_discard(&mut g);
        g.pick(if pay { Opt::Yes } else { Opt::No });
        let (diamond_in, land_in) = if pay {
            (Zone::Battlefield, Zone::Graveyard)
        } else {
            (Zone::Graveyard, Zone::Hand)
        };
        assert_eq!(g.s.object(diamond).zone(), diamond_in);
        assert_eq!(g.s.object(land).zone(), land_in);
    }
}

/// A token copy of it asks too, and a token not paid for never enters.
#[test]
fn a_token_copy_asks_too() {
    for pay in [true, false] {
        let mut g = game();
        g.give(g.me, DIAMOND.name, Zone::Battlefield);
        let land = g.give(g.me, LAND.name, Zone::Hand);
        let spell = g.give(g.me, DUPLICATE.name, Zone::Hand);
        let life = g.s.player(g.me).life();
        cast_and_resolve(&mut g, spell);
        asks_whether_to_discard(&mut g);
        g.pick(if pay { Opt::Yes } else { Opt::No });
        let diamonds = if pay { 2 } else { 1 };
        assert_eq!(on_battlefield(&g, DIAMOND.name), diamonds);
        let land_in = if pay { Zone::Graveyard } else { Zone::Hand };
        assert_eq!(g.s.object(land).zone(), land_in);
        if pay {
            g.pass_both();
        }
        assert!(g.s.stack().is_empty());
        let gained = i16::from(pay);
        assert_eq!(g.s.player(g.me).life(), life + gained);
    }
}

/// A land played asks before it moves: its controller picks two untapped lands to sacrifice,
/// one at a time, and it enters.
#[test]
fn a_played_land_sacrifices_two_lands_to_enter() {
    let mut g = game();
    let vale = g.give(g.me, VALE.name, Zone::Hand);
    let lands = [
        g.give(g.me, LAND.name, Zone::Battlefield),
        g.give(g.me, DUAL.name, Zone::Battlefield),
    ];
    g.pick(Opt::PlayLand(vale));
    assert!(matches!(g.s.pending(), Pending::EnterPaying { .. }));
    assert_eq!(g.s.object(vale).zone(), Zone::Hand, "not yet entered");
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose, d.prompt.part, d.len()),
        (
            DecisionKind::ChooseObject,
            Purpose::Sacrifice,
            Part::Pick,
            2
        )
    );
    g.pick_object(lands[1]);
    for land in lands {
        assert_eq!(g.s.object(land).zone(), Zone::Graveyard, "sacrificed");
    }
    assert_eq!(g.s.object(vale).zone(), Zone::Battlefield);
    assert_eq!(g.s.stack().len(), 1, "its enters trigger");
}

/// With one untapped land, the land played cannot be paid for: it goes to its owner's
/// graveyard, nothing sees it enter, and it was still the turn's land play.
#[test]
fn a_played_land_that_cannot_be_paid_for_goes_to_the_graveyard() {
    let mut g = game();
    let vale = g.give(g.me, VALE.name, Zone::Hand);
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    let next = g.give(g.me, LAND.name, Zone::Hand);
    g.pick(Opt::PlayLand(vale));
    assert_eq!(g.s.object(vale).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert!(g.s.stack().is_empty(), "nothing saw it enter");
    let d = g.current();
    assert!(
        index_of(&d, Opt::PlayLand(next)).is_none(),
        "the land play is used"
    );
}

/// A land played as a copy of the land in a graveyard asks what the copied land asks: the two
/// lands to sacrifice, which join it in the graveyard before the copy enters. It enters as the
/// copy all the same, tapped, and the copied trigger sees it (see CR 707.5).
#[test]
fn a_land_played_as_a_copy_pays_for_the_copied_land() {
    let mut g = game();
    let mimic = g.give(g.me, MIMIC.name, Zone::Hand);
    let vale = g.give(g.me, VALE.name, Zone::Graveyard);
    let lands = [
        g.give(g.me, LAND.name, Zone::Battlefield),
        g.give(g.me, DUAL.name, Zone::Battlefield),
    ];
    g.pick(Opt::PlayLand(mimic));
    assert!(matches!(g.s.pending(), Pending::EnterCopying { .. }));
    assert_eq!(g.current().prompt.purpose, Purpose::EnterAsCopy);
    g.pick(Opt::Object(vale));
    assert!(matches!(
        g.s.pending(),
        Pending::EnterPaying { copied: Some(copied), .. } if *copied == vale
    ));
    g.pick_object(lands[1]);
    for land in lands {
        assert_eq!(g.s.object(land).zone(), Zone::Graveyard, "sacrificed");
    }
    assert_eq!(g.s.object(mimic).zone(), Zone::Battlefield);
    assert_eq!(g.s.copiable(mimic).names(&g.t)[0], Some(VALE.name));
    assert!(g.s.object(mimic).is_tapped());
    assert_eq!(g.s.stack().len(), 1, "the copied enters trigger");
}

/// Declined, the land enters as itself and untapped, with no cost to pay.
#[test]
fn a_land_that_copies_nothing_asks_nothing_more() {
    let mut g = game();
    let mimic = g.give(g.me, MIMIC.name, Zone::Hand);
    g.give(g.me, VALE.name, Zone::Graveyard);
    g.pick(Opt::PlayLand(mimic));
    g.pick(Opt::Done);
    assert_eq!(g.s.object(mimic).zone(), Zone::Battlefield);
    assert!(!g.s.object(mimic).is_tapped());
    assert!(g.s.stack().is_empty());
}

/// One whose cost is X cards of a graveyard takes the X of the spell: its controller exiles that many
/// and then chooses a kind of counter for each, the same kind again if they like.
#[test]
fn a_cost_of_x_cards_takes_the_x_of_the_spell() {
    let mut g = game();
    let first = g.give(g.me, DIAMOND.name, Zone::Graveyard);
    let second = g.give(g.me, VALE.name, Zone::Graveyard);
    let spell = g.give(g.me, STITCHED.name, Zone::Hand);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        let one = Opt::Number(1);
        let asks_for_x = d.candidates.options().any(|option| option == one);
        g.pick(if asks_for_x { one } else { Opt::Done });
    }
    g.pass_both();
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::AddCounterKind, "{d:?}");
    g.pick(Opt::Number(CounterKind::PlusZeroPlusTwo as u8));
    assert_eq!(g.s.object(first).zone(), Zone::Exile);
    assert_eq!(g.s.object(second).zone(), Zone::Graveyard, "a land");
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(spell, CounterKind::PlusZeroPlusTwo), 1);
}

/// Put onto the battlefield by an effect, or created as a token copy, it was no spell with an X, so it
/// exiles nothing, asks nothing and enters with no counter (see CR 107.3m).
#[test]
fn an_x_that_no_spell_chose_is_zero() {
    for name in [REANIMATE.name, DUPLICATE.name] {
        let mut g = game();
        let returned = name == REANIMATE.name;
        let zone = if returned {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        g.give(g.me, STITCHED.name, zone);
        let spell = g.give(g.me, name, Zone::Hand);
        cast_and_resolve(&mut g, spell);
        assert_eq!(g.current().kind, DecisionKind::Priority, "{name}");
        let expected = if returned { 1 } else { 2 };
        assert_eq!(on_battlefield(&g, STITCHED.name), expected, "{name}");
    }
}

/// The sacrifice is asked of the player who puts the land onto the battlefield, and not of the one
/// who controls it there (see CR 110.2a).
#[test]
fn a_land_put_under_an_opponents_control_costs_the_player_who_put_it() {
    for tolled in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        // The Toll's controller has one land and the player who casts the sorcery two, or none.
        g.give(them, TOLL.name, Zone::Battlefield);
        g.give(them, LAND.name, Zone::Battlefield);
        for _ in 0..if tolled { 2 } else { 0 } {
            g.give(me, LAND.name, Zone::Battlefield);
        }
        let gift = g.give(me, LAND.name, Zone::Graveyard);
        let spell = g.give(me, GIFT.name, Zone::Hand);
        cast_and_resolve(&mut g, spell);
        assert_eq!(g.s.controller(gift), them);
        let lands = |player| {
            (g.s.battlefield().iter())
                .filter(|&&p| g.s.controller(p) == player)
                .filter(|&&p| g.s.definition_name(&g.t, p) == LAND.name)
                .count()
        };
        assert_eq!(lands(me), usize::from(tolled));
        assert_eq!(lands(them), 2);
    }
}
