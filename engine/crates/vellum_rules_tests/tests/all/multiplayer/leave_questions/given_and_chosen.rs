//! Costs that name other players, with three opponents: "Have each other player gain 5 life" and "X is
//! the number of cards in an opponent's hand".

use vellum_card::effect::build::{cards_in, gain_life, you};
use vellum_card::{Amount, CastingOption, Governed, PlayerRules, RuleChange, When};

use super::*;

/// "Rather than pay this spell's mana cost, you may have each other player gain 5 life."
static GIFT: CardDef = card(
    "Test Gift",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(9, [0; 6]),
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        casting: &[CastingOption::Alternative {
            cost: ManaCost::NONE,
            parts: &[CostPart::EachOtherPlayerGainsLife(5)],
            condition: None,
        }],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "You can't gain life."
static BLIGHT: CardDef = card(
    "Test Blight",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "{X}, {T}: You gain 1 life. X is the number of cards in an opponent's hand."
static BARGAIN: CardDef = card(
    "Test Bargain",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of_parts(&[
            CostPart::GenericMana(&Amount::Count(&cards_in(
                Zone::Hand,
                &Players::ChosenForCost,
                Filter::Any,
            ))),
            CostPart::TAP,
        ]))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{X}. X is the number of cards in an opponent's graveyard as you cast this spell. You gain X life."
static LOOT: CardDef = card(
    "Test Loot",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{X}"),
        abilities: &[
            Ability::rule_change(&RuleChange::spell_x_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::ChosenForCost,
                Filter::Any,
            ))))
            .on_the_stack(),
            Ability::spell().effect(&vellum_card::Effect::GainLife {
                player: you(),
                amount: Amount::X,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static NAMED_CARDS: CardTable = CardTable::new(&[&LAND, &GIFT, &BLIGHT, &BARGAIN]);
static LOOT_CARDS: CardTable = CardTable::new(&[&LAND, &LOOT]);
const LOOT_DECK: &Decklist = &[(40, "Test Land"), (6, "Test Loot")];
const NAMED_DECK: &Decklist = &[
    (40, "Test Land"),
    (6, "Test Gift"),
    (6, "Test Blight"),
    (6, "Test Bargain"),
];

fn life(g: &Table, player: Seat) -> i64 {
    crate::facade::layout::Number::to_i64(g.s.player(player).life())
}

/// Empties the hands, which the test then fills.
fn table() -> Table {
    table_of(&NAMED_CARDS, NAMED_DECK)
}

fn table_of(cards: &'static CardTable, deck: &'static Decklist) -> Table {
    let mut g = Table::with(cards, deck, TurnStep::PostcombatMain);
    for player in [Seat::P0, Seat::P1, Seat::P2, Seat::P3] {
        let hand = g.s.zone(ZoneKey::Of(player, Zone::Hand));
        for slot in crate::fixture_slots(hand) {
            g.s.board().place(slot, Zone::Library).unwrap();
        }
    }
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    g
}

fn position(d: &Decision<Large>, wanted: impl Fn(Opt<Large>) -> bool) -> Option<u16> {
    (d.candidates.options())
        .position(wanted)
        .map(|i| u16::try_from(i).unwrap())
}

/// Every other player gains the life, and one who left does not. It can't be paid while one of them
/// can't gain life (see CR 119.7).
#[test]
fn each_other_player_gains_the_life_of_one_cost() {
    let mut g = table();
    g.put(Seat::P0, "Test Gift", 1, Zone::Hand);
    g.concede(Seat::P2);
    let d = g.decide();
    let cast = position(&d, |o| matches!(o, Opt::Cast { .. })).expect("nobody stops it");
    g.answer(cast);
    assert_eq!(
        [Seat::P0, Seat::P1, Seat::P3].map(|p| life(&g, p)),
        [20, 25, 25]
    );

    let mut g = table();
    g.put(Seat::P0, "Test Gift", 1, Zone::Hand);
    g.put(Seat::P3, "Test Blight", 1, Zone::Battlefield);
    let d = g.decide();
    assert!(
        position(&d, |o| matches!(o, Opt::Cast { .. })).is_none(),
        "{d:?}"
    );
}

/// The opponent is chosen first, among those for whom there is the mana, and X stays what their hand
/// was.
#[test]
fn an_opponent_for_whom_the_mana_is_short_is_not_offered() {
    let mut g = table();
    g.put(Seat::P0, "Test Bargain", 1, Zone::Battlefield);
    g.put(Seat::P0, "Test Land", 2, Zone::Battlefield);
    g.put(Seat::P1, "Test Land", 2, Zone::Hand);
    g.put(Seat::P2, "Test Land", 3, Zone::Hand);
    let d = g.decide();
    let activate = position(&d, |o| matches!(o, Opt::Activate { .. })).expect("P3's hand is empty");
    g.answer(activate);
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::ChoosePlayer);
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        [Opt::Player(Seat::P1), Opt::Player(Seat::P3)]
    );
    g.answer(0);
    let tapped =
        g.s.battlefield()
            .iter()
            .filter(|&&slot| g.s.object(slot).is_tapped());
    assert_eq!(tapped.count(), 3, "the artifact and both lands");
}

/// Each different number of the opponents' graveyards for which there is the mana is one X: neither the
/// sum of them, nor a number between, nor the same one twice.
#[test]
fn each_opponents_number_is_one_value_of_a_defined_x() {
    let mut g = table_of(&LOOT_CARDS, LOOT_DECK);
    g.put(Seat::P0, "Test Loot", 1, Zone::Hand);
    g.put(Seat::P0, "Test Land", 3, Zone::Battlefield);
    g.put(Seat::P1, "Test Land", 1, Zone::Graveyard);
    g.put(Seat::P2, "Test Land", 3, Zone::Graveyard);
    g.put(Seat::P3, "Test Land", 4, Zone::Graveyard);
    let d = g.decide();
    let cast = position(&d, |o| matches!(o, Opt::Cast { .. })).expect("X may be 1");
    g.answer(cast);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(
        d.candidates.options().collect::<Vec<_>>(),
        [Opt::Number(1), Opt::Number(3)]
    );
}
