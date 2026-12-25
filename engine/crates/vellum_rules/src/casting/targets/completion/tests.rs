//! How many payability checks the search makes for an X that no choice of targets can pay for.

use vellum_card::effect::build::target;
use vellum_card::prelude::{card, creature, permanents};
use vellum_card::{
    Ability, CardDef, Castings, Effect, Face, FaceIx, Filter, ManaCost, Players, Recipients,
    RuleChange, SpellCost, TargetKind, TargetSpec, Types,
};
use vellum_kernel::format::Format;
use vellum_kernel::table::CardTable;

use crate::ids::Seat;
use crate::layout::Small;
use crate::profile::Profile;
use crate::replacement::event::Sink;
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zone::Place;

use super::super::{Itself, costs};

static LAND: CardDef = card("Test Land", &[Face::EMPTY.types(Types::LAND)]);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

/// {X}: "Tap X target permanents."
static ADVICE: CardDef = card(
    "Test Advice",
    &[Face::EMPTY
        .cost(ManaCost::X)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::exactly_x(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Tap(target()))])],
);

/// "This spell costs {3} less to cast if it targets a creature": it prices no other spell.
static REBUKE: CardDef = card(
    "Test Rebuke",
    &[Face::EMPTY.types(Types::INSTANT).abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_CREATURE,
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])],
);

const TARGETS_A_CREATURE: Filter = Filter::Targets {
    what: &Recipients::Permanents(permanents(creature())),
    only: false,
};

/// "Spells you cast that target a creature cost {1} less to cast."
static DISCOUNT: CardDef = card(
    "Test Discount",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_CREATURE,
            SpellCost::Less(1),
        ))])],
);

/// "Spells that target a creature cost {2} more to cast."
static TAX: CardDef = card(
    "Test Tax",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            TARGETS_A_CREATURE,
            SpellCost::More(2),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &ADVICE, &REBUKE, &DISCOUNT, &TAX]);

/// Whether Test Advice with `x` is payable by a player who can pay for a raise of at most
/// `most`, and how many times the search asked, with `permanents` on the battlefield.
fn search(permanents: &[(usize, &CardDef)], x: u64, most: i64) -> (bool, usize) {
    let deck = [
        (20, LAND.name),
        (20, BEAR.name),
        (5, ADVICE.name),
        (5, REBUKE.name),
        (5, DISCOUNT.name),
        (5, TAX.name),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [&deck, &deck]).expect("a legal table");
    let mut s = State::<Small>::new(&t, 5, Profile::EXACT).expect("a game");
    let me = Seat::P0;
    let mut give = |name: &str, zone| {
        let slot = *(s.library(me).iter())
            .find(|&&slot| s.definition_name(&t, slot) == name)
            .expect("one left in the library");
        s.move_object(&mut Sink::off(), slot, zone, Place::Top)
            .expect("room");
        slot
    };
    for &(count, card) in permanents {
        for _ in 0..count {
            give(card.name, Zone::Battlefield);
        }
    }
    let advice = give(ADVICE.name, Zone::Hand);
    crate::rederive(&mut s, &t).expect("room for the layers");
    assert!(costs::priced(&t), "Test Rebuke is in the decks");
    let face = &ADVICE.faces[0];
    let mut asked = 0;
    let found = costs::some_payable(
        &s,
        &t,
        face.spell_ability_with(Castings::NONE),
        face,
        me,
        Itself::casting(advice, FaceIx::FRONT, Castings::NONE),
        x,
        &mut |raise| {
            asked += 1;
            Ok(raise.mana <= most)
        },
    )
    .expect("room for the search");
    (found, asked)
}

#[test]
fn an_unpayable_x_is_refused_in_a_few_checks() {
    // Nothing prices this spell by its targets, though another card of the game has such a
    // rule: one check answers for all 24 * 23 * ... * 17 orders of 8 targets.
    let unpriced = [(16, &LAND), (8, &BEAR)];
    assert_eq!(search(&unpriced, 8, -1), (false, 1));
    assert_eq!(search(&unpriced, 8, 0), (true, 1));

    // One rule lowers the price for a creature, by too little.
    let lowered = [(16, &LAND), (7, &BEAR), (1, &DISCOUNT)];
    let (found, asked) = search(&lowered, 8, -2);
    assert!(!found && asked <= 4, "{asked} checks");
    // It would be enough, but there is no creature to target.
    let (found, asked) = search(&[(19, &LAND), (1, &DISCOUNT)], 8, -1);
    assert!(!found && asked <= 4, "{asked} checks");

    // One rule raises it, and 8 targets can't leave out every creature.
    let raised = [(6, &LAND), (14, &BEAR), (1, &TAX)];
    let (found, asked) = search(&raised, 8, 1);
    assert!(!found && asked <= 4, "{asked} checks");
}

#[test]
fn a_payable_choice_among_priced_targets_is_found() {
    // Only a choice with a creature is cheap enough.
    assert!(search(&[(16, &LAND), (1, &BEAR), (1, &DISCOUNT)], 8, -1).0);
    // Seven permanents are no creatures, so 7 targets avoid the tax and 8 do not.
    let taxed = [(6, &LAND), (14, &BEAR), (1, &TAX)];
    assert!(search(&taxed, 7, 0).0);
    assert!(!search(&taxed, 8, 0).0);
    assert!(search(&taxed, 8, 2).0);
    // Both rules apply to one creature: together they add {1}, and either is counted once.
    let both = [(1, &LAND), (4, &BEAR), (1, &TAX), (1, &DISCOUNT)];
    assert!(search(&both, 3, 0).0);
    assert!(!search(&both, 4, 0).0);
    assert!(search(&both, 4, 1).0);
}
