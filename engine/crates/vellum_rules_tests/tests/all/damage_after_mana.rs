//! What a triggered mana ability does after its mana, where the creature with it is sacrificed for
//! that mana: "Whenever a player taps a land for mana, that player adds one mana of any type that
//! land produced. Then that land deals 1 damage to that player."

use vellum_card::effect::build::damage_from;
use vellum_card::{
    Ability, Added, Amount, CardDef, Cost, CostPart, Face, Filter, ManaChange, ManaColor, ManaSet,
    ObjectAbility, Objects, Players, Recipients, Tapped, Types, Zone,
};
use vellum_kernel::Number as _;

use super::cast::Game;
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

static CARDS: CardTable = CardTable::new(&[&IMP, &TOWER]);

/// The life left to the player who has sacrificed one of `imps` creatures to the land.
fn life_after(imps: usize) -> i64 {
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
    g.s.player(g.me).life().to_i64()
}

#[test]
fn a_creature_sacrificed_for_the_mana_has_no_land_deal_damage() {
    assert_eq!(life_after(1), 20);
}

/// The one that stays still triggers.
#[test]
fn a_creature_that_stays_has_the_land_deal_damage() {
    assert_eq!(life_after(2), 19);
}
