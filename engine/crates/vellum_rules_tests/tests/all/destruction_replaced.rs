//! An Aura that is sacrificed in place of its land's destruction, checked at the same time as a
//! state-based action would put that Aura into a graveyard itself: a case that no card in the
//! rules library's scenarios shows.

use vellum_card::effect::build::{modify, sacrifice, sequence, that_card, this};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Duration, Face, Filter, Keywords, LayerSpec, ManaCost, Modification,
    Objects, Players, Replacement, Subtype, SubtypeWords, Subtypes, TargetSpec, Types,
};

use super::LAND;
use super::cast::Game;
use super::shield_counters::settle;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

/// "Enchant land you control. Enchanted land is a 3/3 creature. If enchanted land would be
/// destroyed, instead sacrifice this Aura and that land gains indestructible until end of turn."
static EMERGENCE: CardDef = card(
    "Test Emergence",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        abilities: &[
            Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddTypes(Types::CREATURE),
                ],
            }),
            Ability::replacing(&Replacement::if_destroyed(Objects::AttachedTo)).effect(&sequence(
                &[
                    sacrifice(this()),
                    modify(
                        that_card(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                ],
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &EMERGENCE]);
const DECK: &[(u8, &str)] = &[(30, LAND.name), (4, EMERGENCE.name)];

#[test]
fn an_aura_that_may_no_longer_enchant_its_dying_land_still_saves_it() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let them = g.s.next_player(me);
    let land = g.give(me, LAND.name, Zone::Battlefield);
    let aura = g.give(me, EMERGENCE.name, Zone::Battlefield);
    g.s.board().attach(aura, land);
    // The Aura enchants only a land its controller controls, so the check that finds the land's
    // lethal damage finds the Aura too.
    g.s.board().set_controller(land, them);
    g.s.board().set_damage(land, 3);
    settle(&mut g);
    crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);
    let kept = g.s.derived(land);
    assert!(kept.keywords.contains(Keywords::INDESTRUCTIBLE));
    assert!(!kept.types.contains(Types::CREATURE));
}
