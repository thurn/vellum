//! Effects that replace what a tap of a land makes: "one mana of a color of your choice instead of
//! any other type and amount" and "mana of a color of your choice instead of any other type"
//! ([`ManaChange::ReplaceWithChosen`]), and "colorless mana instead of any
//! other type" ([`ManaChange::ReplaceType`]).

use vellum_card::effect::build::change_mana;
use vellum_card::prelude::nonbasic_land;
use vellum_card::{
    Added, Amount, ChosenManaAmount, Duration, ManaChange, ManaCost, Supertypes, Tapped, Term,
    card, mana as cost,
};

use super::shared::take;
use crate::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, Face, ManaColor, ManaSet, ObjectAbility, Purpose, Subtype,
    Subtypes, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::mana;
use crate::facade::profile::Payment;
use crate::facade::replacement::event::Sink;
use crate::facade::rng::SplitMix64;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const LAND: Filter = Filter::Types(Types::LAND);

static CHOICE: ManaChange = ManaChange::ReplaceWithChosen {
    tapped: LAND,
    amount: ChosenManaAmount::One,
};
static RECOLOR: ManaChange = ManaChange::ReplaceWithChosen {
    tapped: LAND,
    amount: ChosenManaAmount::Same,
};
static MORE_OF_IT: ManaChange = ManaChange::adds(Tapped::A(LAND), Added::TypeProduced);
static PALE: ManaChange = ManaChange::ReplaceType {
    tapped: nonbasic_land(),
    to: ManaColor::Colorless,
};
/// "If a land is tapped for mana, it produces {B} instead of any other type."
static DARK: ManaChange = ManaChange::ReplaceType {
    tapped: LAND,
    to: ManaColor::Black,
};
/// "If tapped for mana, Islands produce {G} and Swamps produce {W} instead of any other type."
static ISLANDS: ManaChange = ManaChange::ReplaceType {
    tapped: Filter::Subtype(Subtype::Island),
    to: ManaColor::Green,
};
static SWAMPS: ManaChange = ManaChange::ReplaceType {
    tapped: Filter::Subtype(Subtype::Swamp),
    to: ManaColor::White,
};
static MORE_GREEN: ManaChange = ManaChange::Adds {
    tapped: Tapped::A(LAND),
    added: Added::Of(ManaSet::one(ManaColor::Green)),
    produced: None,
};
static TWICE: ManaChange = ManaChange::Multiplies {
    tapped: LAND,
    by: 2,
};

const fn sorcery(cost: ManaCost) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Until end of turn, if you tap a land for mana, it produces one mana of a color of your choice
/// instead of any other type and amount."
static MAGE: CardDef = card(
    "Test Mage",
    &[Face {
        abilities: &[Ability::spell().effect(&change_mana(&CHOICE, Duration::EndOfTurn))],
        ..sorcery(ManaCost::NONE)
    }],
);
/// "Until end of turn, if a player taps a nonbasic land for mana, it produces colorless mana instead
/// of any other type."
static MOON: CardDef = card(
    "Test Moon",
    &[Face {
        abilities: &[Ability::spell().effect(&change_mana(&PALE, Duration::EndOfTurn))],
        ..sorcery(ManaCost::NONE)
    }],
);
static GROWTH: CardDef = card(
    "Test Growth",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&MORE_GREEN)],
        ..Face::EMPTY
    }],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&TWICE)],
        ..Face::EMPTY
    }],
);
/// The two replacements as abilities of permanents.
static CHOOSER: CardDef = card(
    "Test Chooser",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&CHOICE)],
        ..Face::EMPTY
    }],
);
static PALENESS: CardDef = card(
    "Test Paleness",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&PALE)],
        ..Face::EMPTY
    }],
);
/// "If a land you control is tapped for mana, it produces mana of a color of your choice instead of
/// any other type."
static RECOLORER: CardDef = card(
    "Test Recolorer",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&RECOLOR)],
        ..Face::EMPTY
    }],
);
/// "Whenever a player taps a land for mana, that player adds one mana of any type that land
/// produced."
static FLARE: CardDef = card(
    "Test Flare",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&MORE_OF_IT)],
        ..Face::EMPTY
    }],
);
/// "{T}: Add {C}{C}."
static RUIN: CardDef = card(
    "Test Ruin",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana(
        Cost::TAP,
        ManaSet::of(ManaColor::Colorless, 2),
    )])],
);
static DARKNESS: CardDef = card(
    "Test Darkness",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&DARK)],
        ..Face::EMPTY
    }],
);
static TWIST: CardDef = card(
    "Test Twist",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::mana_change(&ISLANDS),
            Ability::mana_change(&SWAMPS),
        ],
        ..Face::EMPTY
    }],
);
/// A land that is an Island and a Swamp.
static DUAL: CardDef = card(
    "Test Dual",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island, Subtype::Swamp]))],
);
/// "{1}, {T}: Add {W}{U}."
static SIGNET: CardDef = card(
    "Test Prism",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of(cost("{1}"), &[vellum_card::CostPart::TAP]),
            &[Term::one(ManaColor::White), Term::one(ManaColor::Blue)],
        )],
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
/// "{T}: Add {G}{G}."
static GROVE: CardDef = card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::mana(Cost::TAP, ManaSet::of(ManaColor::Green, 2))])],
);
/// "{T}: Add {G} for each creature on the battlefield.", with none there.
static BARREN: CardDef = card(
    "Test Barren",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&vellum_card::effect::build::permanents(Filter::Types(
                Types::CREATURE,
            ))),
        )],
    )])],
);
static RED_WHITE: CardDef = card("Test Red White", &[sorcery(cost("{R}{W}"))]);
static REDS: CardDef = card("Test Reds", &[sorcery(cost("{R}{R}"))]);
static RED: CardDef = card("Test Red", &[sorcery(cost("{R}"))]);
static ONE: CardDef = card("Test One", &[sorcery(cost("{1}"))]);
static TWO: CardDef = card("Test Two", &[sorcery(cost("{2}"))]);
static GREENS: CardDef = card("Test Greens", &[sorcery(cost("{G}{G}"))]);

static CARDS: CardTable = CardTable::new(&[
    &MAGE, &MOON, &GROWTH, &DOUBLER, &CHOOSER, &PALENESS, &SIGNET, &LAKE, &GROVE, &BARREN,
    &RED_WHITE, &RED, &ONE, &TWO, &GREENS, &RECOLORER, &FLARE, &RUIN, &REDS, &DARKNESS, &TWIST,
    &DUAL,
]);
const DECK: &Decklist = &[
    (4, "Test Mage"),
    (4, "Test Moon"),
    (4, "Test Growth"),
    (4, "Test Doubler"),
    (4, "Test Chooser"),
    (4, "Test Paleness"),
    (4, "Test Prism"),
    (16, "Test Lake"),
    (4, "Test Grove"),
    (4, "Test Barren"),
    (4, "Test Red White"),
    (4, "Test Red"),
    (4, "Test One"),
    (4, "Test Two"),
    (4, "Test Greens"),
    (4, "Test Recolorer"),
    (4, "Test Flare"),
    (4, "Test Ruin"),
    (4, "Test Reds"),
    (4, "Test Darkness"),
    (4, "Test Twist"),
    (4, "Test Dual"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Has both players tap their own permanents for mana whenever they like.
fn by_hand(g: &mut Game) {
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        taps_mana: PlayerSet::only(g.me).union(PlayerSet::only(g.them)),
        ..Profile::EXACT
    });
}

/// `player` casts the free sorcery `name` on their turn and it resolves.
fn resolve(g: &mut Game, player: Seat, name: &str) {
    g.main(player);
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
    // A player who taps by hand is not asked to pass while their own spell is alone on the stack.
    if !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

fn tap(slot: Slot, color: ManaColor) -> Opt {
    Opt::Mana { slot, color }
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

/// Taps the land in `slot`, whichever way priority names its one mana ability.
fn tap_grove(g: &mut Game, slot: Slot) {
    let d = g.current();
    let green = tap(slot, ManaColor::Green);
    let one = if index_of(&d, green).is_some() {
        green
    } else {
        activate(slot)
    };
    take(g, one);
}

fn choose_color(g: &mut Game, color: ManaColor, among: usize) {
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::ManaColor, "{d:?}");
    assert_eq!(d.len(), among, "{d:?}");
    let picked =
        (0..d.len())
            .map(crate::facade::Choice::at)
            .find(|&c| match d.candidates.option(c) {
                Some(Opt::Mana { color: of, .. }) => of == color,
                Some(Opt::Number(n)) => usize::from(n) == color.index(),
                _ => false,
            });
    g.choose(picked.unwrap_or_else(|| panic!("{color:?} not offered in {d:?}")));
}

fn pool(g: &Game, player: Seat) -> [u8; 6] {
    g.s.player(player).mana().amounts()
}

/// The color is chosen for each tap, and a land that makes two mana makes one.
#[test]
fn each_tap_makes_one_mana_of_a_color_chosen_for_it() {
    let mut g = game();
    let me = g.me;
    by_hand(&mut g);
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    resolve(&mut g, me, MAGE.name);
    // A land that enters later in the turn is changed too.
    let grove = g.give(me, GROVE.name, Zone::Battlefield);
    take(&mut g, tap(lake, ManaColor::Blue));
    choose_color(&mut g, ManaColor::Red, 5);
    assert_eq!(pool(&g, me), [0, 0, 0, 1, 0, 0]);
    tap_grove(&mut g, grove);
    choose_color(&mut g, ManaColor::White, 5);
    assert_eq!(pool(&g, me), [1, 0, 0, 1, 0, 0]);
}

#[test]
fn only_the_taps_of_the_player_who_controlled_it_are_changed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    by_hand(&mut g);
    let grove = g.give(them, GROVE.name, Zone::Battlefield);
    resolve(&mut g, me, MAGE.name);
    g.main(them);
    tap_grove(&mut g, grove);
    assert_eq!(pool(&g, them), [0, 0, 0, 0, 2, 0]);
}

#[test]
fn two_of_them_change_no_more_than_one() {
    let mut g = game();
    let me = g.me;
    by_hand(&mut g);
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    resolve(&mut g, me, MAGE.name);
    resolve(&mut g, me, MAGE.name);
    take(&mut g, tap(lake, ManaColor::Blue));
    choose_color(&mut g, ManaColor::Black, 5);
    assert_eq!(pool(&g, me), [0, 0, 1, 0, 0, 0]);
}

/// The solver plans each land as one mana of any color, and never as the two it made before.
#[test]
fn a_payment_counts_each_land_as_one_mana_of_any_color() {
    let mut g = game();
    let me = g.me;
    let lands = [LAKE.name, GROVE.name].map(|name| g.give(me, name, Zone::Battlefield));
    let red_white = g.give(me, RED_WHITE.name, Zone::Hand);
    assert!(!g.offers_cast(red_white));
    resolve(&mut g, me, MAGE.name);
    assert!(g.offers_cast(red_white));
    g.pick(cast(red_white));
    assert_eq!(g.s.object(red_white).zone(), Zone::Stack);
    assert!(lands.iter().all(|&land| g.s.object(land).is_tapped()));
    assert_eq!(pool(&g, me), [0; 6]);

    let mut g = game();
    g.give(me, GROVE.name, Zone::Battlefield);
    let two = g.give(me, TWO.name, Zone::Hand);
    assert!(g.offers_cast(two));
    resolve(&mut g, me, MAGE.name);
    assert!(!g.offers_cast(two), "the land makes one mana now");
}

#[test]
fn a_land_that_makes_no_mana_still_makes_none() {
    let mut g = game();
    let me = g.me;
    g.give(me, BARREN.name, Zone::Battlefield);
    let one = g.give(me, ONE.name, Zone::Hand);
    resolve(&mut g, me, MAGE.name);
    assert!(!g.offers_cast(one));
}

/// By hand, the player names a color only where several leave the cost payable.
#[test]
fn a_payment_by_hand_asks_for_a_color_that_pays() {
    for (name, colors) in [(RED.name, 1), (ONE.name, 5)] {
        for land in [LAKE.name, GROVE.name] {
            let mut g = game();
            let me = g.me;
            by_hand(&mut g);
            let land = g.give(me, land, Zone::Battlefield);
            let spell = g.give(me, name, Zone::Hand);
            resolve(&mut g, me, MAGE.name);
            g.pick(cast(spell));
            let mut asked = 0;
            for _ in 0..6 {
                let d = g.current();
                if d.kind == DecisionKind::Priority {
                    break;
                }
                if d.prompt.purpose == Purpose::ManaColor {
                    asked = d.len();
                }
                g.choose(crate::facade::Choice(0));
            }
            assert_eq!(g.s.object(spell).zone(), Zone::Stack);
            assert!(g.s.object(land).is_tapped());
            assert_eq!(pool(&g, me), [0; 6]);
            assert_eq!(asked, if colors == 1 { 0 } else { colors }, "{name}");
        }
    }
}

/// The player picks the order of two replacements (CR 616.1): one mana after doubling, or two of the
/// chosen color.
#[test]
fn doubled_mana_is_all_of_the_chosen_color() {
    let mut g = game();
    let me = g.me;
    by_hand(&mut g);
    let doubler = g.give(me, DOUBLER.name, Zone::Battlefield);
    let lakes = [(); 2].map(|()| g.give(me, LAKE.name, Zone::Battlefield));
    resolve(&mut g, me, MAGE.name);
    let mut made = Vec::new();
    for (lake, doubled_first) in lakes.into_iter().zip([true, false]) {
        take(&mut g, tap(lake, ManaColor::Blue));
        let d = g.current();
        assert_eq!(d.prompt.purpose, Purpose::Replace);
        let double = index_of(&d, Opt::Object(doubler)).expect("the doubler");
        let other = crate::facade::Choice(u16::from(double == crate::facade::Choice(0)));
        g.choose(if doubled_first { double } else { other });
        choose_color(&mut g, ManaColor::Red, 5);
        made.push(pool(&g, me)[ManaColor::Red.index()]);
    }
    assert_eq!(made, [1, 3]);
}

/// The amount stays, all of it is of the one color, and a trigger on the type produced sees that
/// color (CR 106.12b). The other player's lands are not changed.
#[test]
fn mana_of_a_chosen_color_keeps_its_amount() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    by_hand(&mut g);
    let ruin = g.give(me, RUIN.name, Zone::Battlefield);
    let grove = g.give(me, GROVE.name, Zone::Battlefield);
    let theirs = g.give(them, GROVE.name, Zone::Battlefield);
    for _ in 0..2 {
        // The second has nothing left to change, so nobody is asked for an order.
        g.give(me, RECOLORER.name, Zone::Battlefield);
    }
    g.main(me);
    let d = g.current();
    let colorless = tap(ruin, ManaColor::Colorless);
    let one = if index_of(&d, colorless).is_some() {
        colorless
    } else {
        activate(ruin)
    };
    take(&mut g, one);
    choose_color(&mut g, ManaColor::Red, 5);
    assert_eq!(pool(&g, me), [0, 0, 0, 2, 0, 0]);
    g.give(me, FLARE.name, Zone::Battlefield);
    tap_grove(&mut g, grove);
    choose_color(&mut g, ManaColor::Blue, 5);
    assert_eq!(pool(&g, me), [0, 3, 0, 2, 0, 0]);
    g.main(them);
    tap_grove(&mut g, theirs);
    assert_eq!(pool(&g, them), [0, 0, 0, 0, 3, 0]);
}

/// The solver offers each color for all of a land's mana, and never two colors from one land.
#[test]
fn a_payment_counts_all_of_a_lands_mana_as_one_color() {
    let mut g = game();
    let me = g.me;
    let grove = g.give(me, GROVE.name, Zone::Battlefield);
    let [reds, greens, red_white] =
        [REDS.name, GREENS.name, RED_WHITE.name].map(|name| g.give(me, name, Zone::Hand));
    g.main(me);
    assert!(!g.offers_cast(reds));
    g.give(me, RECOLORER.name, Zone::Battlefield);
    assert!(g.offers_cast(reds) && g.offers_cast(greens));
    assert!(!g.offers_cast(red_white));
    g.pick(cast(reds));
    assert_eq!(g.s.object(reds).zone(), Zone::Stack);
    assert!(g.s.object(grove).is_tapped());
    assert_eq!(pool(&g, me), [0; 6]);
}

/// The type changes and the amount does not, for each player's nonbasic lands alone.
#[test]
fn a_nonbasic_land_makes_as_much_colorless_mana() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    by_hand(&mut g);
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    let groves = [me, them].map(|player| (player, g.give(player, GROVE.name, Zone::Battlefield)));
    resolve(&mut g, me, MOON.name);
    take(&mut g, tap(lake, ManaColor::Blue));
    assert_eq!(pool(&g, me), [0, 1, 0, 0, 0, 0]);
    for (player, grove) in groves {
        g.main(player);
        tap_grove(&mut g, grove);
        assert_eq!(pool(&g, player)[4..], [0, 2]);
    }
}

#[test]
fn a_payment_counts_colorless_mana_from_a_nonbasic_land() {
    let mut g = game();
    let me = g.me;
    g.give(me, GROVE.name, Zone::Battlefield);
    let greens = g.give(me, GREENS.name, Zone::Hand);
    let two = g.give(me, TWO.name, Zone::Hand);
    assert!(g.offers_cast(greens));
    resolve(&mut g, me, MOON.name);
    assert!(!g.offers_cast(greens));
    g.pick(cast(two));
    assert_eq!(g.s.object(two).zone(), Zone::Stack);
    assert_eq!(pool(&g, me), [0; 6]);
}

/// A triggered mana ability's mana is not the land's.
#[test]
fn mana_that_a_trigger_adds_keeps_its_type() {
    for (change, made) in [
        (MOON.name, [0, 0, 0, 0, 1, 2]),
        (MAGE.name, [0, 0, 0, 1, 1, 0]),
    ] {
        let mut g = game();
        let me = g.me;
        by_hand(&mut g);
        g.give(me, GROWTH.name, Zone::Battlefield);
        let grove = g.give(me, GROVE.name, Zone::Battlefield);
        resolve(&mut g, me, change);
        tap_grove(&mut g, grove);
        if change == MAGE.name {
            choose_color(&mut g, ManaColor::Red, 5);
        }
        assert_eq!(pool(&g, me), made, "{change}");
    }
}

/// Every order of the two makes one mana that is either colorless or of a chosen color, so the
/// player is asked which comes first.
#[test]
fn a_chosen_color_and_colorless_mana_are_ordered_by_the_player() {
    let mut g = game();
    let me = g.me;
    by_hand(&mut g);
    let grove = g.give(me, GROVE.name, Zone::Battlefield);
    resolve(&mut g, me, MOON.name);
    resolve(&mut g, me, MAGE.name);
    tap_grove(&mut g, grove);
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.len()), (Purpose::Replace, 2));
    g.choose(crate::facade::Choice(0));
    if g.current().prompt.purpose == Purpose::ManaColor {
        choose_color(&mut g, ManaColor::Red, 5);
    }
    assert_eq!(pool(&g, me).iter().sum::<u8>(), 1);
}

/// On seeded boards, whether a cost can be paid, the plans that pay it and a payment by hand agree
/// with the brute force over sequences of mana abilities.
#[test]
fn payments_agree_with_the_reference_on_seeded_boards() {
    let none = mana::Paying::NOTHING;
    let mut rng = SplitMix64::new(0x4D41_4745);
    let (mut payable, mut steps) = (0, 0);
    for board in 0..200 {
        let mut g = game();
        let me = g.me;
        let mut placed = Vec::new();
        for _ in 0..=rng.below(3) {
            let lands = [LAKE.name, GROVE.name, SIGNET.name];
            placed.push(lands[rng.below(3) as usize]);
        }
        for change in [
            CHOOSER.name,
            RECOLORER.name,
            PALENESS.name,
            GROWTH.name,
            FLARE.name,
            DOUBLER.name,
        ] {
            if rng.below(3) == 0 {
                placed.push(change);
            }
        }
        for name in &placed {
            g.give(me, name, Zone::Battlefield);
        }
        g.current();
        let mut below = |n| rng.below(n) as u8;
        let symbols = [
            below(3) / 2,
            below(3) / 2,
            0,
            below(3) / 2,
            below(2),
            below(3) / 2,
        ];
        let cost = ManaCost::new(below(3), symbols);
        let expected = crate::facade::reference::reference_sequences(&g.s, &g.t, me, cost);
        let Some(expected) = expected else {
            continue;
        };
        let about = format!("board {board}: {placed:?} pays {cost:?}");
        let all = Bitboard::EMPTY;
        assert_eq!(
            mana::payable(&g.s, &g.t, me, cost, all, none),
            Ok(expected),
            "{about}"
        );
        let plans = mana::plans(&g.s, &g.t, &mut Sink::off(), me, cost, all, false, none).unwrap();
        assert_eq!(!plans.is_empty(), expected, "{about}");
        for plan in plans.iter() {
            let mut paid = g.s;
            mana::pay(&mut paid, &g.t, &mut Sink::off(), me, cost, all, plan, none).unwrap();
        }
        payable += usize::from(expected);
        for first in [true, false].into_iter().filter(|_| expected) {
            let (mut by_hand, mut left) = (g.s, cost);
            let mut taken = 0;
            while !left.is_zero() {
                let options = mana::manual_options(&by_hand, &g.t, me, left, all, none).unwrap();
                let options = options.as_slice();
                assert!(!options.is_empty(), "{about}: {left:?} is left");
                let option = options[if first { 0 } else { options.len() - 1 }];
                let sink = &mut Sink::off();
                let paid = mana::manual_pay(&mut by_hand, &g.t, sink, me, left, option, none);
                left = paid.unwrap().0;
                taken += 1;
                assert!(taken < 40, "{about}");
            }
            steps += taken;
        }
    }
    assert!(payable > 30, "only {payable} payable boards");
    assert!(steps > 100, "only {steps} steps by hand");
}

/// Every land of each player makes as much black mana as it made of its own, colorless too, and
/// what a trigger adds stays green.
#[test]
fn every_land_makes_as_much_black_mana() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    by_hand(&mut g);
    g.give(me, DARKNESS.name, Zone::Battlefield);
    let groves = [me, them].map(|player| (player, g.give(player, GROVE.name, Zone::Battlefield)));
    for (player, grove) in groves {
        g.main(player);
        tap_grove(&mut g, grove);
        assert_eq!(pool(&g, player), [0, 0, 2, 0, 0, 0]);
    }
    let mut g = game();
    let me = g.me;
    by_hand(&mut g);
    g.give(me, DARKNESS.name, Zone::Battlefield);
    g.give(me, GROWTH.name, Zone::Battlefield);
    let lake = g.give(me, LAKE.name, Zone::Battlefield);
    g.main(me);
    take(&mut g, tap(lake, ManaColor::Blue));
    assert_eq!(pool(&g, me), [0, 0, 1, 0, 1, 0]);
}

/// A land that two of them match makes mana of one of their types, which its player names once
/// (see CR 616.1). The two have no order to ask for, and neither have the land's own abilities.
#[test]
fn a_land_of_two_types_makes_one_of_the_new_types() {
    for (doubled, color, made) in [
        (false, ManaColor::Green, [0, 0, 0, 0, 1, 0]),
        (false, ManaColor::White, [1, 0, 0, 0, 0, 0]),
        (true, ManaColor::Green, [0, 0, 0, 0, 2, 0]),
    ] {
        let mut g = game();
        let me = g.me;
        by_hand(&mut g);
        g.give(me, TWIST.name, Zone::Battlefield);
        if doubled {
            g.give(me, DOUBLER.name, Zone::Battlefield);
        }
        let dual = g.give(me, DUAL.name, Zone::Battlefield);
        g.main(me);
        let d = g.current();
        assert!(
            index_of(&d, tap(dual, ManaColor::Black)).is_none(),
            "one way to tap it: {d:?}"
        );
        take(&mut g, tap(dual, ManaColor::Blue));
        choose_color(&mut g, color, 2);
        assert_eq!(pool(&g, me), made);
    }
}

/// A land under two of them that name different types is planned as either, and as nothing else.
#[test]
fn a_payment_counts_a_land_as_either_of_the_new_types() {
    for (name, pays) in [
        (GREENS.name, true),
        (RED.name, false),
        (TWO.name, true),
        (RED_WHITE.name, false),
    ] {
        let mut g = game();
        let me = g.me;
        g.give(me, TWIST.name, Zone::Battlefield);
        for _ in 0..2 {
            g.give(me, DUAL.name, Zone::Battlefield);
        }
        let spell = g.give(me, name, Zone::Hand);
        g.main(me);
        assert_eq!(g.offers_cast(spell), pays, "{name}");
        if pays {
            g.pick(cast(spell));
            assert_eq!(g.s.object(spell).zone(), Zone::Stack);
            assert_eq!(pool(&g, me), [0; 6]);
        }
    }
}

/// By hand, only the type that leaves the cost payable is made, without a question.
#[test]
fn a_payment_by_hand_makes_the_type_that_pays() {
    let mut g = game();
    let me = g.me;
    by_hand(&mut g);
    g.give(me, TWIST.name, Zone::Battlefield);
    let duals = [(); 2].map(|()| g.give(me, DUAL.name, Zone::Battlefield));
    let spell = g.give(me, GREENS.name, Zone::Hand);
    g.main(me);
    g.pick(cast(spell));
    for _ in 0..8 {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            break;
        }
        assert_ne!(d.prompt.purpose, Purpose::ManaColor, "{d:?}");
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert!(duals.iter().all(|&dual| g.s.object(dual).is_tapped()));
    assert_eq!(pool(&g, me), [0; 6]);
}
