//! What a triggered mana ability does after its mana, where the creature with it is sacrificed for
//! that mana: "Whenever a player taps a land for mana, that player adds one mana of any type that
//! land produced. Then that land deals 1 damage to that player."

use vellum_card::effect::build::damage_from;
use vellum_card::{
    Ability, Added, Amount, CardDef, Cost, CostPart, Face, Filter, ManaChange, ManaColor, ManaCost,
    ManaSet, ObjectAbility, Objects, Players, Recipients, Tapped, Types, Zone,
};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::cast::{Game, cast};
use crate::facade::{CardTable, Opt, PlayerSet, Profile};

static IMP: CardDef = vellum_card::definition::card(
    "Test Imp",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        abilities: &[Ability::mana_change(&ManaChange::adds(
            Tapped::A(Filter::Types(Types::LAND)),
            Added::TypeProduced,
        ))
        .effect(&damage_from(
            Objects::TriggeredOn,
            &Recipients::Players(Players::ThatPlayer),
            Amount::Fixed(1),
        ))],
        ..Face::EMPTY
    }],
);

static MULTIPLIER: CardDef = vellum_card::definition::card(
    "Test Multiplier",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        abilities: &[Ability::mana_change(&ManaChange::Multiplies {
            tapped: Filter::Types(Types::LAND),
            by: 2,
        })],
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TWO_BLACK: CardDef = vellum_card::definition::card(
    "Two Black",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(0, [0, 0, 2, 0, 0, 0]),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static THREE_BLACK: CardDef = vellum_card::definition::card(
    "Three Black",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(0, [0, 0, 3, 0, 0, 0]),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}: Add {C}. {T}, Sacrifice a creature: Add {B}{B}."
static TOWER: CardDef = vellum_card::definition::card(
    "Test Tower",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(
                Cost::of_parts(&[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Types(Types::CREATURE)),
                ]),
                ManaSet::of(ManaColor::Black, 2),
            ),
        ],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&IMP, &MULTIPLIER, &BEAR, &TWO_BLACK, &THREE_BLACK, &TOWER]);

/// The life and black mana of the player who has sacrificed one of `imps` creatures to the land.
fn after_sacrifice(imps: usize) -> (i64, u64) {
    let deck = &[(30, IMP.name), (30, TOWER.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    let tower = g.give(g.me, TOWER.name, Zone::Battlefield);
    for _ in 0..imps {
        g.give(g.me, IMP.name, Zone::Battlefield);
    }
    g.pick(Opt::Activate {
        slot: tower,
        ability: ObjectAbility::own(1),
    });
    assert!(g.s.object(tower).is_tapped());
    let black = g.s.player(g.me).mana().amounts()[ManaColor::Black.index()].to_u64();
    (g.s.player(g.me).life().to_i64(), black)
}

#[test]
fn a_creature_sacrificed_for_the_mana_has_no_land_deal_damage() {
    assert_eq!(after_sacrifice(1), (20, 2));
}

/// The one that stays still triggers.
#[test]
fn a_creature_that_stays_has_the_land_deal_damage() {
    assert_eq!(after_sacrifice(2), (19, 3));
}

/// Sacrificing the sole mana-adding creature cannot pay for a {B}{B}{B} spell.
#[test]
fn sacrificing_the_only_mana_adder_cannot_pay_for_three_mana() {
    let deck = &[(20, IMP.name), (20, TOWER.name), (20, THREE_BLACK.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, TOWER.name, Zone::Battlefield);
    g.give(g.me, IMP.name, Zone::Battlefield);
    let spell = g.give(g.me, THREE_BLACK.name, Zone::Hand);
    assert!(!g.offers_cast(spell));
}

/// Sacrificing the sole mana-adding creature pays for {B}{B} with no black mana left over.
#[test]
fn sacrificing_the_only_mana_adder_pays_for_two_mana_with_none_left() {
    let deck = &[(20, IMP.name), (20, TOWER.name), (20, TWO_BLACK.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, TOWER.name, Zone::Battlefield);
    g.give(g.me, IMP.name, Zone::Battlefield);
    let spell = g.give(g.me, TWO_BLACK.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(
        g.s.player(g.me).mana().amounts()[ManaColor::Black.index()].to_u64(),
        0
    );
    assert_eq!(g.s.player(g.me).life().to_i64(), 20);
}

/// With a second creature to sacrifice instead, the mana-adding creature stays and pays {B}{B}{B}.
#[test]
fn sacrificing_another_creature_keeps_the_mana_adder_for_three_mana() {
    let deck = &[
        (15, IMP.name),
        (15, BEAR.name),
        (15, TOWER.name),
        (15, THREE_BLACK.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, TOWER.name, Zone::Battlefield);
    g.give(g.me, IMP.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, THREE_BLACK.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(
        g.s.player(g.me).mana().amounts()[ManaColor::Black.index()].to_u64(),
        0
    );
    assert_eq!(g.s.player(g.me).life().to_i64(), 19);
}

/// Replacement effects on the sacrificed creature are not dropped with triggered additions.
#[test]
fn a_replacement_multiplier_still_applies_when_its_creature_is_sacrificed() {
    let deck = &[(30, MULTIPLIER.name), (30, TOWER.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    let tower = g.give(g.me, TOWER.name, Zone::Battlefield);
    g.give(g.me, MULTIPLIER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: tower,
        ability: ObjectAbility::own(1),
    });
    assert_eq!(
        g.s.player(g.me).mana().amounts()[ManaColor::Black.index()].to_u64(),
        4
    );
}
