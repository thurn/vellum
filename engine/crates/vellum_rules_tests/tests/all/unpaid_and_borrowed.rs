//! A creature that is exiled unless mana was spent to cast it
//! (`Replacement::this_instead_if_unpaid`), and a delayed ability on casting a card that a
//! permission lets its player play (`Trigger::CASTS_THIS_WAY`, `Trigger::PLAYS_THIS_WAY`), with test-only cards.

use vellum_card::effect::build::{
    delay_with, exile, permit_cast, sequence, those, top_of_library, you,
};
use vellum_card::prelude::{
    Ability, Amount, CardDef, CastTerms, CastingOption, Castings, Cost, Duration, Effect, Face,
    FaceIx, ManaColor, ManaSet, Objects, Players, Trigger, Types, card, mana,
};
use vellum_card::{ObjectAbility, Replacement};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "If this creature would enter and it wasn't cast or no mana was spent to cast it, exile it
/// instead."
const UNPAID: &[Ability] = &[Ability::replacing(&Replacement::this_instead_if_unpaid(
    Zone::Exile,
))];

/// A {0} creature, so no mana is ever spent to cast it.
static NOTHING: CardDef = card(
    "Test Unpaid Nothing",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(UNPAID)],
);

/// A {1} creature.
static ONE: CardDef = card(
    "Test Unpaid One",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(UNPAID)],
);

/// "{0}: Exile the top card of your library. Until end of turn, you may play it. When you cast a
/// spell this way, you lose life equal to its mana value."
static LENDER: CardDef = card(
    "Test Lender",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::CASTS_THIS_WAY).effect(&Effect::LoseLife {
            player: Players::OwnerOf(Objects::TriggeredOn),
            amount: Amount::ManaValue(Objects::TriggeredOn),
        }),
    ])],
);

/// "Until end of turn, whenever you play a land or cast a spell this way, you lose 1 life."
const LOSES_ONE: Ability = Ability::triggered(&Trigger::PLAYS_THIS_WAY).effect(&Effect::LoseLife {
    player: Players::You,
    amount: Amount::Fixed(1),
});

/// "{0}: Exile the top two cards of your library. You may play those cards this turn. Until end of
/// turn, whenever you play a land or cast a spell this way, you lose 1 life."
static LENDER_OF_TWO: CardDef = card(
    "Test Lender Of Two",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
            delay_with(1, those()),
        ])),
        LOSES_ONE,
    ])],
);

/// [`LENDER_OF_TWO`], where "mana of any type can be spent to cast them".
static LENDER_FOR_ANY_MANA: CardDef = card(
    "Test Lender For Any Mana",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_mana(),
            ),
            delay_with(1, those()),
        ])),
        LOSES_ONE,
    ])],
);

/// "You may cast this card from exile.", a {0} artifact.
static OWN: CardDef = card(
    "Test Borrowed Own",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ARTIFACT)
        .casting(&[CastingOption::FromExile])],
);

/// "{T}: Add {C}."
static WASTES: CardDef = card(
    "Test Unpaid Wastes",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

/// A {2} artifact.
static ROCK: CardDef = card(
    "Test Borrowed Rock",
    &[Face::EMPTY.cost(mana("{2}")).types(Types::ARTIFACT)],
);

static CARDS: CardTable = CardTable::new(&[
    &NOTHING,
    &ONE,
    &LENDER,
    &LENDER_OF_TWO,
    &LENDER_FOR_ANY_MANA,
    &OWN,
    &WASTES,
    &ROCK,
    &LAND,
]);

const DECK: &Decklist = &[
    (4, NOTHING.name),
    (4, ONE.name),
    (2, LENDER.name),
    (1, LENDER_OF_TWO.name),
    (1, LENDER_FOR_ANY_MANA.name),
    (1, OWN.name),
    (8, WASTES.name),
    (4, ROCK.name),
    (17, LAND.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn cast(slot: Slot) -> Opt {
    Opt::cast(slot, FaceIx::FRONT, Castings::NONE)
}

#[test]
fn a_creature_cast_for_no_mana_is_exiled_instead_of_entering() {
    let mut g = game();
    let me = g.me;
    let creature = g.give(me, NOTHING.name, Zone::Hand);
    g.pick(cast(creature));
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Exile);
}

#[test]
fn a_creature_that_mana_was_spent_on_enters() {
    let mut g = game();
    let me = g.me;
    g.give(me, WASTES.name, Zone::Battlefield);
    let creature = g.give(me, ONE.name, Zone::Hand);
    g.pick(cast(creature));
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
}

#[test]
fn a_spell_cast_under_the_permission_costs_life_equal_to_its_mana_value() {
    let mut g = game();
    let me = g.me;
    let lender = g.give(me, LENDER.name, Zone::Battlefield);
    g.give(me, WASTES.name, Zone::Battlefield);
    g.give(me, WASTES.name, Zone::Battlefield);
    let rock = g.on_top(me, ROCK.name);
    g.pick(Opt::Activate {
        slot: lender,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.pick(cast(rock));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 18);
}

#[test]
fn a_land_played_under_the_permission_costs_no_life() {
    let mut g = game();
    let me = g.me;
    let lender = g.give(me, LENDER.name, Zone::Battlefield);
    let land = g.on_top(me, LAND.name);
    g.pick(Opt::Activate {
        slot: lender,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(me).life(), 20);
}

/// The ability waits for what the effect's own permission made of each card (see CR 400.7i), and the
/// card that says "You may cast this card from exile" is cast by that permission. The other card
/// exiled with it is still played this way.
#[test]
fn a_card_cast_by_its_own_permission_is_not_played_this_way() {
    let mut g = game();
    let me = g.me;
    let lender = g.give(me, LENDER_OF_TWO.name, Zone::Battlefield);
    let land = g.on_top(me, LAND.name);
    let own = g.on_top(me, OWN.name);
    g.pick(Opt::Activate {
        slot: lender,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.pick(cast(own));
    assert_eq!(g.s.stack().len(), 1, "only the spell");
    g.pass_both();
    assert_eq!(g.s.object(own).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(me).life(), 20);
    g.pick(Opt::PlayLand(land));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 19);
    assert!(g.s.stack().is_empty());
}

/// The effect's permission offers what the card's own does not, mana of any type, so the spell is
/// cast under it and is one cast this way.
#[test]
fn a_card_with_its_own_permission_is_played_this_way_under_a_wider_one() {
    let mut g = game();
    let me = g.me;
    let lender = g.give(me, LENDER_FOR_ANY_MANA.name, Zone::Battlefield);
    let own = g.on_top(me, OWN.name);
    g.pick(Opt::Activate {
        slot: lender,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.pick(cast(own));
    assert_eq!(g.s.stack().len(), 2, "the spell and the ability");
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 19);
}
