//! "Spend only black and/or red mana on X." ([`CostPart::SpendOnlyOnXColors`]) and "the amount of {B}
//! spent on X" ([`PaidAmount::ColorSpentOnX`]): which X the mana allows, how much black mana the
//! automatic payment spends on X, and what a payment by hand spent on it (see CR 107.3, CR 601.2h).

use vellum_card::effect::build::you;
use vellum_card::{
    Amount, Colors, CostPart, Effect, Governed, PaidAmount, Players, RuleChange, When, card, mana,
};

use super::cast::{Game, cast, index_of};
use crate::facade::card::{Ability, CardDef, Face, ManaColor, ManaSet, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Large, Opt, Payment, Profile, Replay, Scratch, Step, apply,
    next,
};

/// {X}{2}{B}: "Spend only black and/or red mana on X. You gain life equal to the amount of {B} spent
/// on X."
static GIFT: CardDef = card(
    "Test Black Gift",
    &[Face {
        types: Types::SORCERY,
        cost: mana("{X}{2}{B}"),
        has_mana_cost: true,
        additional_cost: &[CostPart::SpendOnlyOnXColors(
            Colors::BLACK.union(Colors::RED),
        )],
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Paid(PaidAmount::ColorSpentOnX(ManaColor::Black)),
        })],
        ..Face::EMPTY
    }],
);

static BLACK_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Black));
static RED_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Red));
static GREEN_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Green));

const fn land(ability: &'static Ability) -> Face {
    Face::EMPTY
        .types(Types::LAND)
        .abilities(std::slice::from_ref(ability))
}

static BLACK: CardDef = card("Test Black Land", &[land(&BLACK_MANA)]);
static RED: CardDef = card("Test Red Land", &[land(&RED_MANA)]);
static GREEN: CardDef = card("Test Green Land", &[land(&GREEN_MANA)]);

const fn permission(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

/// "You may spend mana as though it were mana of any color."
static ANY_COLOR: CardDef = card(
    "Test Permission",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&permission(
            Governed::SpendAsAnyColorForAnything,
        ))])],
);
/// "You may spend red mana as though it were black mana."
static RED_AS_BLACK: CardDef = card(
    "Test Red As Black",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&permission(
            Governed::SpendColorAsColor {
                from: ManaColor::Red,
                to: ManaColor::Black,
            },
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&GIFT, &BLACK, &RED, &GREEN, &ANY_COLOR, &RED_AS_BLACK]);
const DECK: &[(u8, &str)] = &[
    (4, GIFT.name),
    (12, BLACK.name),
    (12, RED.name),
    (12, GREEN.name),
    (4, ANY_COLOR.name),
    (4, RED_AS_BLACK.name),
];

/// A game with these black, red and green lands, and the slot of the spell in hand.
fn game(payment: Payment, lands: [usize; 3]) -> (Game, Slot) {
    let profile = Profile {
        payment,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    for (count, land) in lands.into_iter().zip([&BLACK, &RED, &GREEN]) {
        for _ in 0..count {
            g.give(g.me, land.name, Zone::Battlefield);
        }
    }
    let spell = g.give(g.me, GIFT.name, Zone::Hand);
    (g, spell)
}

/// Casts the spell for `x`, once no greater X is offered.
fn cast_for(g: &mut Game, spell: Slot, x: u8) {
    g.pick(cast(spell));
    let d = g.current();
    // Where only an X of 0 can be paid for, nothing is asked.
    if d.kind != DecisionKind::X {
        assert_eq!(x, 0, "{d:?}");
        return;
    }
    let next = x + 1;
    assert!(index_of(&d, Opt::Number(next)).is_none(), "{d:?}");
    g.pick(Opt::Number(x));
}

#[test]
fn the_automatic_payment_spends_the_most_black_mana_on_x() {
    // The lands, the greatest X they pay for, and the black mana spent on it.
    for (lands, x, gained) in [
        ([4, 2, 0], 3, 3),
        ([2, 4, 0], 3, 1),
        ([1, 5, 0], 3, 0),
        ([6, 0, 0], 3, 3),
        // Green mana pays only for {2}.
        ([2, 1, 5], 2, 1),
        ([1, 0, 6], 0, 0),
    ] {
        let (mut g, spell) = game(Payment::KeepMostPayable, lands);
        let before = g.s.player(g.me).life();
        cast_for(&mut g, spell, x);
        while g.current().kind == DecisionKind::PaymentPlan {
            g.choose(Choice(0));
        }
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), before + gained, "{lands:?}");
    }
}

/// The player pays by hand with one black mana for {B} and, of the rest, as much black mana as they
/// like: what is over {B} was spent on X.
#[test]
fn a_payment_by_hand_counts_the_black_mana_it_spent() {
    for (blacks, gained) in [(1, 0), (2, 1), (3, 2), (4, 2)] {
        let (mut g, spell) = game(Payment::Manual, [4, 4, 0]);
        let before = g.s.player(g.me).life();
        g.pick(cast(spell));
        g.pick(Opt::Number(2));
        let mut paid = 0;
        while g.current().kind == DecisionKind::ManaPayment {
            let color = if paid < blacks {
                ManaColor::Black
            } else {
                ManaColor::Red
            };
            let d = g.current();
            let mana = d
                .candidates
                .options()
                .find(|option| matches!(option, Opt::Mana { color: made, .. } if *made == color));
            g.pick(mana.unwrap_or_else(|| panic!("{color:?} in {d:?}")));
            paid += 1;
        }
        // With four black mana spent, the red lands alone are left, so the last one is not asked for.
        assert_eq!(paid, if blacks == 4 { 4 } else { 5 }, "{blacks} black");
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), before + gained, "{blacks} black");
    }
}

/// A cost in the small layout has no room for nine hybrid symbols of one pair, so the game asks for
/// the large one, which offers the X and counts the mana spent on it.
#[test]
fn a_large_x_widens_the_game() {
    let (mut g, spell) = game(Payment::Greedy, [10, 2, 0]);
    let mut large = g.s.widen();
    let casts = index_of(&g.current(), cast(spell)).expect("the spell is castable");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, casts);
    assert!(matches!(
        next(&mut g.s, &g.t, &mut g.x, &mut Replay),
        Step::Over(_)
    ));

    let me = g.me;
    let mut x = Scratch::<Large>::new();
    let before = large.player(me).life();
    let nine = Opt::Number(9);
    let mut picked = false;
    loop {
        let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
            panic!("the game goes on");
        };
        let choice = if d.kind == DecisionKind::X {
            picked = true;
            d.candidates.options().position(|option| option == nine)
        } else if picked && large.stack().is_empty() {
            break;
        } else if picked {
            Some(0)
        } else {
            let casts = |option| matches!(option, Opt::Cast { .. });
            d.candidates.options().position(casts)
        };
        let choice = choice.unwrap_or_else(|| panic!("nothing to pick in {d:?}"));
        apply(&mut large, &g.t, &mut x, &mut Replay, Choice::at(choice));
    }
    assert_eq!(large.player(me).life(), before + 9);
}

/// With a permission, red mana pays {B}, so all the black mana spent can be spent on X, by the
/// automatic payment and by hand.
#[test]
fn red_mana_pays_the_black_symbol_so_that_x_counts_all_the_black_mana() {
    for permission in [&ANY_COLOR, &RED_AS_BLACK] {
        // The black and red lands, and the black mana spent on an X of 3.
        for (lands, gained) in [([3, 3], 3), ([2, 4], 2), ([6, 0], 3), ([0, 6], 0)] {
            let (mut g, spell) = game(Payment::KeepMostPayable, [lands[0], lands[1], 0]);
            g.give(g.me, permission.name, Zone::Battlefield);
            let before = g.s.player(g.me).life();
            cast_for(&mut g, spell, 3);
            while g.current().kind == DecisionKind::PaymentPlan {
                g.choose(Choice(0));
            }
            g.pass_both();
            let name = permission.name;
            assert_eq!(g.s.player(g.me).life(), before + gained, "{name} {lands:?}");
        }

        let (mut g, spell) = game(Payment::Manual, [3, 3, 0]);
        g.give(g.me, permission.name, Zone::Battlefield);
        let before = g.s.player(g.me).life();
        g.pick(cast(spell));
        g.pick(Opt::Number(3));
        while g.current().kind == DecisionKind::ManaPayment {
            let d = g.current();
            let mana = (d.candidates.options()).find(|option| matches!(option, Opt::Mana { .. }));
            g.pick(mana.unwrap_or_else(|| panic!("no mana in {d:?}")));
        }
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), before + 3, "{}", permission.name);
    }
}
