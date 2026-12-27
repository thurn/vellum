//! "Enchanted creature can't be the target of spells or abilities your opponents control"
//! ([`Governed::CantBeTargetedByOpponents`] of [`Objects::AttachedTo`]), with test-only cards (see
//! CR 601.2c and CR 608.2b). "Your opponents" are those of the Aura's controller.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static COVER: CardDef = card(
    "Test Cover",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CantBeTargetedByOpponents(Objects::AttachedTo),
                when: When::Never,
            }),
        ])],
);
static BOLT: CardDef = card(
    "Test Bolt",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])],
);
/// An artifact with "{0}: This deals 1 damage to target creature."
static PINGER: CardDef = card(
    "Test Pinger",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            })])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &COVER, &BOLT, &PINGER]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, BEAR.name),
    (2, COVER.name),
    (3, BOLT.name),
    (2, PINGER.name),
];

/// Whether `player`, whose turn it becomes, can target `creature` with a spell and with an ability.
fn can_target(g: &mut Game, player: Seat, creature: Slot) -> [bool; 2] {
    let before = (g.s, g.t.clone());
    g.main(player);
    let bolt = g.give(player, BOLT.name, Zone::Hand);
    let pinger = g.give(player, PINGER.name, Zone::Battlefield);
    let set_up = g.s;
    let answers = [
        cast(bolt),
        Opt::Activate {
            slot: pinger,
            ability: ObjectAbility::own(0),
        },
    ]
    .map(|act| {
        g.s = set_up;
        g.pick(act);
        let d = g.decide();
        object_index(&d, creature).is_some()
    });
    (g.s, g.t) = before;
    answers
}

#[test]
fn only_opponents_of_the_auras_controller_are_stopped() {
    // The Aura's controller enchants a creature of their own, then one of the opponent's: that
    // opponent can't target their own creature either.
    for its_own in [true, false] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let host = g.give(
            if its_own { me } else { them },
            BEAR.name,
            Zone::Battlefield,
        );
        // Creatures without the Aura, so that every spell has a target.
        let others = [me, them].map(|p| g.give(p, BEAR.name, Zone::Battlefield));
        // Identical creatures are offered as one, so the host differs from the others.
        g.s.board().set_damage(host, 1);
        let cover = g.give(me, COVER.name, Zone::Battlefield);
        g.s.board().attach(cover, host);
        assert_eq!(can_target(&mut g, me, host), [true; 2], "{its_own}");
        assert_eq!(can_target(&mut g, them, host), [false; 2], "{its_own}");
        assert_eq!(can_target(&mut g, them, others[0]), [true; 2]);
        // It follows the Aura, and ends as that leaves.
        g.s.board().attach(cover, others[0]);
        assert_eq!(can_target(&mut g, them, host), [true; 2]);
        assert_eq!(can_target(&mut g, them, others[0]), [false; 2]);
        let sink = &mut g.x.events;
        g.s.move_object(sink, cover, Zone::Graveyard, Place::Top)
            .unwrap();
        assert_eq!(can_target(&mut g, them, others[0]), [true; 2]);
    }
}

/// Its only target is illegal by then, so the spell does nothing (see CR 608.2b).
#[test]
fn a_spell_on_the_stack_loses_its_target_as_the_aura_arrives() {
    for covered in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let host = g.give(me, BEAR.name, Zone::Battlefield);
        g.give(them, BEAR.name, Zone::Battlefield);
        g.main(them);
        let bolt = g.give(them, BOLT.name, Zone::Hand);
        g.pick(cast(bolt));
        g.pick_object(host);
        if covered {
            let cover = g.give(me, COVER.name, Zone::Battlefield);
            g.s.board().attach(cover, host);
        }
        g.pass_both();
        let dealt: u64 = g.s.object(host).damage().into();
        assert_eq!(dealt, if covered { 0 } else { 2 });
    }
}
