//! What a view says of the damage a merged commander deals.

use super::{GameEvent, Moment, Side, StopsSetting, player_view};
use vellum_engine::card::{CardDef, Face, FaceIx, Supertypes, Types};
use vellum_engine::event::Sink;
use vellum_engine::{
    CardTable, Decklist, Format, GameTable, Large, Observation, Profile, Seat, State, Zone,
};

static LEADER: CardDef = vellum_card::card(
    "Test Leader",
    &[Face {
        supertypes: Supertypes::LEGENDARY,
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(5),
        toughness: Some(5),
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&LEADER, &BEAR]);
const DECK: &Decklist = &[(40, "Test Bear")];
const COMMANDERS: &Decklist = &[(1, "Test Leader")];

/// The damage plate names its source by the object that `from` refers to, so that object must
/// show the commander's card: when the commander is on top of a merged permanent, the
/// permanent's own slot shows it, and the commander's slot shows the card underneath.
#[test]
fn a_merged_commanders_damage_names_the_object_that_shows_it() {
    for top in [true, false] {
        let table = GameTable::with_commanders(
            Format::commander(),
            &CARDS,
            &[DECK, DECK],
            &[COMMANDERS, COMMANDERS],
            &[],
        )
        .unwrap();
        let mut state = State::<Large>::deal(&table, 1, Profile::EXACT).unwrap();
        let commander = crate::protocol::build::slots_by_id(state.commanders_of(Seat::P0))
            .next()
            .unwrap();
        let bear = state.library(Seat::P0)[0];
        state.board().place(bear, Zone::Battlefield).unwrap();
        state.board().place(commander, Zone::Stack).unwrap();
        vellum_engine::rederive(&mut state, &table).unwrap();
        let spell = state.spell(state.object_ref(commander)).unwrap();
        let onto = state.permanent_at(bear).unwrap();
        state
            .merge(&mut Sink::off(), spell, FaceIx::FRONT, onto, top)
            .unwrap();
        vellum_engine::rederive(&mut state, &table).unwrap();
        state.add_commander_damage(Seat::P1, commander, 2);
        let hit = state
            .damage_player(state.object_ref(bear), Seat::P1, 2, true, 2)
            .unwrap();

        let view = player_view(
            &table,
            Observation::new(&state, Seat::P1),
            Moment::Playing,
            StopsSetting::default(),
            &[hit],
        );
        let [damage] = &view.players.at(Side::YOU).commander_damage[..] else {
            panic!("expected damage from one commander, top {top}");
        };
        assert_eq!(damage.amount, 2);
        let shown = (view.objects.iter())
            .find(|object| object.slot == damage.from)
            .and_then(|object| object.name.as_deref());
        assert_eq!(shown, Some("Test Leader"), "top {top}");
        assert_eq!(
            view.events.last(),
            Some(&GameEvent::CommanderDamage {
                player: Side::YOU,
                from: damage.from,
                amount: 2,
            }),
            "top {top}"
        );
    }
}
