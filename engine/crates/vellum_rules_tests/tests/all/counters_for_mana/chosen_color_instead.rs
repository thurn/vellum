//! "Lands tapped for mana produce mana of the chosen color instead of any other color"
//! ([`ManaChange::ChosenColorInstead`]).

use vellum_card::effect::build::{
    change_mana, choose_value, deal_damage_to, sequence, that_player, you,
};
use vellum_card::effect::{ChoiceEffect, Effect};
use vellum_card::prelude::nonbasic_land;
use vellum_card::{
    Added, ChosenKind, Colors, CostPart, Duration, ManaChange, ManaCost, Subject, Supertypes,
    Tapped, Term, Trigger, card, mana as cost,
};

use crate::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Cost, Face, ManaColor, ManaSet, Players, Purpose, Subtype, Subtypes, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::profile::Payment;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const LAND: Filter = Filter::Types(Types::LAND);

static CHOSEN: ManaChange = ManaChange::ChosenColorInstead { tapped: LAND };
static DARK: ManaChange = ManaChange::ReplaceType {
    tapped: LAND,
    to: ManaColor::Black,
};
static MORE_OF_IT: ManaChange = ManaChange::Adds {
    tapped: Tapped::A(LAND),
    added: Added::TypeProduced,
    produced: None,
};

const fn sorcery(cost: ManaCost) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Choose a color. Until end of turn, lands tapped for mana produce mana of the chosen color
/// instead of any other color."
static GEMS: CardDef = card(
    "Test Gems",
    &[Face {
        abilities: &[Ability::spell().effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            change_mana(&CHOSEN, Duration::EndOfTurn),
        ]))],
        ..sorcery(ManaCost::NONE)
    }],
);
static DARKNESS: CardDef = card(
    "Test Darkness",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&DARK)],
        ..Face::EMPTY
    }],
);
static GROWTH: CardDef = card(
    "Test Growth",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&MORE_OF_IT)],
        ..Face::EMPTY
    }],
);
static LAKE: CardDef = card(
    "Test Lake",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::BASIC)
        .subtypes(Subtypes::of(&[Subtype::Island]))],
);
/// A land that is an Island and a Swamp.
static DUAL: CardDef = card(
    "Test Dual",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island, Subtype::Swamp]))],
);
/// "{T}: Add {C}."
static WASTE: CardDef = card(
    "Test Waste",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana(
        Cost::TAP,
        ManaSet::of(ManaColor::Colorless, 1),
    )])],
);
static RED: CardDef = card("Test Red", &[sorcery(cost("{R}"))]);
static BLUE: CardDef = card("Test Blue", &[sorcery(cost("{U}"))]);

static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana_of(
        Cost::of(cost("{2}"), &[CostPart::TAP]),
        &[Term::devotion_to_chosen()],
    )])],
);
static RED_DEVOTION: CardDef = card(
    "Test Red Devotion",
    &[Face::EMPTY.types(Types::ENCHANTMENT).cost(cost("{R}{R}"))],
);
static BLUE_DEVOTION: CardDef = card(
    "Test Blue Devotion",
    &[Face::EMPTY.types(Types::ENCHANTMENT).cost(cost("{U}"))],
);

/// "{T}: Choose a color of a permanent you control. Add one mana of that color."
static CRATER: CardDef = card(
    "Test Crater",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::mana_effect(
            Cost::TAP,
            ManaSet::any_color(1),
            &OF_A_PERMANENT,
        )])],
);
static OF_A_PERMANENT: Effect =
    Effect::Choice(ChoiceEffect::ChoosePermanentColorForMana(Players::You));
static TWICE: ManaChange = ManaChange::Multiplies {
    tapped: LAND,
    by: 2,
};
static DOUBLING: CardDef = card(
    "Test Doubling",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&TWICE)],
        ..Face::EMPTY
    }],
);

/// A red permanent, whose color the land above chooses.
static BANNER: CardDef = card(
    "Test Banner",
    &[Face {
        types: Types::ENCHANTMENT,
        colors: Colors::RED,
        ..Face::EMPTY
    }],
);

static PALE: ManaChange = ManaChange::ReplaceType {
    tapped: nonbasic_land(),
    to: ManaColor::Colorless,
};
/// "If a player taps a nonbasic land for mana, it produces colorless mana instead of any other
/// type." (As Pale Moon.)
static PALENESS: CardDef = card(
    "Test Paleness",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&PALE)],
        ..Face::EMPTY
    }],
);
static CONTAM: ManaChange = ManaChange::ReplaceIfAtLeast {
    tapped: LAND,
    min_amount: 1,
    replacement: ManaSet::one(ManaColor::Black),
};
/// "If a land is tapped for mana, it produces {B} instead of any other type and amount." (As
/// Contamination.)
static CONTAMINATION: CardDef = card(
    "Test Contamination",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&CONTAM)],
        ..Face::EMPTY
    }],
);
/// "Whenever a player taps a land for mana, this enchantment deals 1 damage to that player." (As
/// Manabarbs.)
static BARBS: CardDef = card(
    "Test Barbs",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(LAND),
            Players::EachPlayer,
        ))
        .effect(&deal_damage_to(that_player(), 1))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &GEMS,
    &DARKNESS,
    &GROWTH,
    &LAKE,
    &DUAL,
    &WASTE,
    &RED,
    &BLUE,
    &SHRINE,
    &RED_DEVOTION,
    &BLUE_DEVOTION,
    &CRATER,
    &DOUBLING,
    &BANNER,
    &PALENESS,
    &CONTAMINATION,
    &BARBS,
]);
const DECK: &Decklist = &[
    (4, "Test Gems"),
    (4, "Test Darkness"),
    (4, "Test Growth"),
    (16, "Test Lake"),
    (4, "Test Dual"),
    (4, "Test Waste"),
    (4, "Test Red"),
    (4, "Test Blue"),
    (4, "Test Shrine"),
    (4, "Test Red Devotion"),
    (4, "Test Blue Devotion"),
    (4, "Test Crater"),
    (4, "Test Doubling"),
    (4, "Test Banner"),
    (4, "Test Paleness"),
    (4, "Test Contamination"),
    (4, "Test Barbs"),
];

/// A game in which both players tap their own lands for mana whenever they like.
fn by_hand() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        taps_mana: PlayerSet::only(g.me).union(PlayerSet::only(g.them)),
        ..Profile::EXACT
    });
    g
}

/// `player` casts the free sorcery on their turn and chooses `color` as it resolves.
fn choose(g: &mut Game, player: Seat, color: ManaColor) {
    g.main(player);
    let spell = g.give(player, GEMS.name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::Priority {
        g.pass_both();
    }
    let d = g.current();
    let picked = (0..d.len()).map(Choice::at).find(
        |&c| matches!(d.candidates.option(c), Some(Opt::Number(n)) if usize::from(n) == color.index()),
    );
    g.choose(picked.unwrap_or_else(|| panic!("{color:?} not offered in {d:?}")));
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// Taps the land in `slot`, naming `printed`, a color of its own.
fn tap(g: &mut Game, slot: Slot, printed: ManaColor) {
    let d = g.current();
    let simple = Opt::Mana {
        slot,
        color: printed,
    };
    let one = if index_of(&d, simple).is_some() {
        simple
    } else {
        Opt::Activate {
            slot,
            ability: crate::facade::card::ObjectAbility::Own(crate::facade::card::AbilityIx::new(
                0,
            )),
        }
    };
    choose_now(g, one);
}

/// Answers the open decision with `opt`, without the pass of a player who could only tap a land.
fn choose_now(g: &mut Game, opt: Opt) {
    let d = g.current();
    let choice = index_of(&d, opt).unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
    g.choose(choice);
}

fn pool(g: &Game, player: Seat) -> [u8; 6] {
    g.s.player(player).mana().amounts()
}

#[test]
fn every_players_lands_make_the_chosen_color_until_end_of_turn() {
    let mut g = by_hand();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, LAKE.name, Zone::Battlefield);
    let theirs = g.give(them, LAKE.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Red);
    tap(&mut g, mine, ManaColor::Blue);
    assert_eq!(pool(&g, me), [0, 0, 0, 1, 0, 0]);
    choose_now(&mut g, Opt::Pass);
    tap(&mut g, theirs, ManaColor::Blue);
    assert_eq!(pool(&g, them), [0, 0, 0, 1, 0, 0]);
    // It untaps in their untap step, by when the effect has ended.
    loop {
        g.decide();
        if (g.s.turn().active(), g.s.turn().step()) == (them, TurnStep::PrecombatMain) {
            break;
        }
        g.pick(Opt::Pass);
    }
    tap(&mut g, theirs, ManaColor::Blue);
    assert_eq!(pool(&g, them), [0, 1, 0, 0, 0, 0]);
}

#[test]
fn colorless_mana_stays_colorless() {
    let mut g = by_hand();
    let me = g.me;
    let waste = g.give(me, WASTE.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Red);
    tap(&mut g, waste, ManaColor::Colorless);
    assert_eq!(pool(&g, me), [0, 0, 0, 0, 0, 1]);
}

#[test]
fn a_land_of_two_types_makes_only_the_chosen_color() {
    let mut g = by_hand();
    let me = g.me;
    let dual = g.give(me, DUAL.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Green);
    let black = Opt::Mana {
        slot: dual,
        color: ManaColor::Black,
    };
    assert!(index_of(&g.current(), black).is_none(), "one way to tap it");
    tap(&mut g, dual, ManaColor::Blue);
    assert_eq!(pool(&g, me), [0, 0, 0, 0, 1, 0]);
}

#[test]
fn a_payment_counts_a_land_as_the_chosen_color_only() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Red);
    let blue = g.give(me, BLUE.name, Zone::Hand);
    let red = g.give(me, RED.name, Zone::Hand);
    g.main(me);
    assert!(!g.offers_cast(blue));
    assert!(g.offers_cast(red));
    g.pick(cast(red));
    assert_eq!(g.s.object(red).zone(), Zone::Stack);
    assert!(g.s.object(lake).is_tapped());
    assert_eq!(pool(&g, me), [0; 6]);
}

/// The player who taps the land orders the two replacements (see CR 616.1), so it makes either
/// color.
#[test]
fn its_player_orders_it_with_a_change_of_type() {
    let made = [0, 1].map(|first| {
        let mut g = by_hand();
        let me = g.me;
        g.give(me, DARKNESS.name, Zone::Battlefield);
        let lake = g.give(me, LAKE.name, Zone::Battlefield);
        choose(&mut g, me, ManaColor::Red);
        tap(&mut g, lake, ManaColor::Blue);
        let d = g.current();
        assert_eq!((d.prompt.purpose, d.len()), (Purpose::Replace, 2));
        g.choose(Choice::at(first));
        pool(&g, me)
    });
    let (black, red) = ([0, 0, 1, 0, 0, 0], [0, 0, 0, 1, 0, 0]);
    assert!(made == [black, red] || made == [red, black], "{made:?}");
}

#[test]
fn mana_of_the_type_produced_is_of_the_chosen_color() {
    let mut g = by_hand();
    let me = g.me;
    g.give(me, GROWTH.name, Zone::Battlefield);
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::White);
    tap(&mut g, lake, ManaColor::Blue);
    assert_eq!(pool(&g, me), [2, 0, 0, 0, 0, 0]);
}

#[test]
fn colorless_mana_must_become_colored_before_the_chosen_color_applies() {
    let mut g = by_hand();
    let me = g.me;
    g.give(me, DARKNESS.name, Zone::Battlefield);
    let waste = g.give(me, WASTE.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Red);
    tap(&mut g, waste, ManaColor::Colorless);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(pool(&g, me), [0, 0, 0, 1, 0, 0]);
}

#[test]
fn paying_by_hand_asks_which_devotion_the_land_counts() {
    let mut g = by_hand();
    let me = g.me;
    let shrine = g.give(me, SHRINE.name, Zone::Battlefield);
    let first = g.give(me, WASTE.name, Zone::Battlefield);
    let second = g.give(me, WASTE.name, Zone::Battlefield);
    g.give(me, BLUE_DEVOTION.name, Zone::Battlefield);
    g.give(me, RED_DEVOTION.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Red);
    tap(&mut g, first, ManaColor::Colorless);
    tap(&mut g, second, ManaColor::Colorless);
    let spell = g.give(me, RED.name, Zone::Hand);
    choose_now(&mut g, cast(spell));
    // The shrine is the only way to finish the payment.
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.len()), (Purpose::ManaColor, 2));
    assert!(index_of(&d, Opt::Number(ManaColor::Blue.index() as u8)).is_some());
    choose_now(&mut g, Opt::Number(ManaColor::Red.index() as u8));
    assert!(g.s.object(shrine).is_tapped());
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(pool(&g, me), [0, 0, 0, 1, 0, 0]);
}

/// The player's pool after they tap a land whose instructions add its mana, which can only be
/// red, beside the enchantments `beside`.
fn crater_under(beside: &[&CardDef]) -> [u8; 6] {
    let mut g = by_hand();
    let me = g.me;
    g.give(me, BANNER.name, Zone::Battlefield);
    for card in beside {
        g.give(me, card.name, Zone::Battlefield);
    }
    let crater = g.give(me, CRATER.name, Zone::Battlefield);
    g.main(me);
    tap(&mut g, crater, ManaColor::Red);
    assert!(g.s.object(crater).is_tapped());
    pool(&g, me)
}

#[test]
fn a_land_whose_instructions_add_its_mana_is_tapped_by_hand() {
    assert_eq!(crater_under(&[]), [0, 0, 0, 1, 0, 0]);
}

#[test]
fn a_change_of_type_replaces_the_mana_that_instructions_add() {
    assert_eq!(crater_under(&[&DARKNESS]), [0, 0, 1, 0, 0, 0]);
}

#[test]
fn a_multiplier_doubles_the_mana_that_instructions_add() {
    assert_eq!(crater_under(&[&DOUBLING]), [0, 0, 0, 2, 0, 0]);
}

#[test]
fn an_added_mana_of_the_type_produced_follows_mana_that_instructions_add() {
    assert_eq!(crater_under(&[&GROWTH]), [0, 0, 0, 2, 0, 0]);
    assert_eq!(crater_under(&[&GROWTH, &DARKNESS]), [0, 0, 2, 0, 0, 0]);
}

#[test]
fn the_chosen_color_replaces_the_mana_that_instructions_add() {
    let mut g = by_hand();
    let me = g.me;
    g.give(me, BANNER.name, Zone::Battlefield);
    let crater = g.give(me, CRATER.name, Zone::Battlefield);
    choose(&mut g, me, ManaColor::Green);
    tap(&mut g, crater, ManaColor::Red);
    assert_eq!(pool(&g, me), [0, 0, 0, 0, 1, 0]);
}

#[test]
fn a_nonbasic_land_whose_instructions_add_its_mana_makes_colorless_under_pale_moon() {
    assert_eq!(crater_under(&[&PALENESS]), [0, 0, 0, 0, 0, 1]);
}

#[test]
fn a_land_whose_instructions_add_its_mana_makes_black_under_contamination() {
    assert_eq!(crater_under(&[&CONTAMINATION]), [0, 0, 1, 0, 0, 0]);
}

#[test]
fn tapping_a_land_whose_instructions_add_its_mana_triggers_manabarbs() {
    let mut g = by_hand();
    let me = g.me;
    g.give(me, BANNER.name, Zone::Battlefield);
    g.give(me, BARBS.name, Zone::Battlefield);
    let crater = g.give(me, CRATER.name, Zone::Battlefield);
    g.main(me);
    tap(&mut g, crater, ManaColor::Red);
    assert_eq!(pool(&g, me), [0, 0, 0, 1, 0, 0]);
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 19);
}
