//! The policy counts each token of a stack, which a large game keeps in one slot, as a permanent
//! of its own (see CR 111.1).

use vellum_cards::{CARDS, names};
use vellum_engine::card::Subtype;
use vellum_engine::event::Sink;
use vellum_engine::ids::{LargeCardIx, LargeSlot, SlotId as _};
use vellum_engine::query::Copiable;
use vellum_engine::zone::Place;
use vellum_engine::{
    DecisionKind, Format, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State, Step,
    TurnStep, Zone, apply, next, observe, rederive,
};
use vellum_search::RolloutPolicy;

/// Artificial Evolution turns an Elf's type into the creature type that most permanents its
/// controller has: three Goblin tokens in one stack, more than the two Elves.
#[test]
fn a_new_creature_type_counts_each_token_of_a_stack() {
    let deck: &[(u8, &str)] = &[
        (1, names::ARTIFICIAL_EVOLUTION),
        (1, names::DRAGON_FODDER),
        (2, names::LLANOWAR_ELVES),
        (30, names::ISLAND),
    ];
    let t = GameTable::new(Format::constructed(), &CARDS, [deck, deck]).unwrap();
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        if d.kind == DecisionKind::Priority
            && d.player == Seat::P0
            && s.turn().active() == Seat::P0
            && s.turn().step() == TurnStep::PrecombatMain
        {
            break;
        }
        apply(&mut s, &t, &mut x, &mut Replay, vellum_engine::Choice(0));
    }
    let mut put = |name: &str, to: Zone| {
        let slot = (s.library(Seat::P0).iter().copied())
            .chain(s.hand_by_definition(Seat::P0).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == name && s.object(slot).zone() != to)
            .expect("the card in our library or hand");
        s.board().place(slot, to).unwrap();
        slot
    };
    put(names::ISLAND, Zone::Battlefield);
    let elf = put(names::LLANOWAR_ELVES, Zone::Battlefield);
    put(names::LLANOWAR_ELVES, Zone::Battlefield);
    let spell = put(names::ARTIFICIAL_EVOLUTION, Zone::Hand);
    let goblins = LargeSlot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .expect("a free pool slot");
    let token: LargeCardIx = t.index_named("Goblin Token").expect("the token");
    s.make_token_stack(&t, goblins, Seat::P0, Copiable::of_card(token), 3)
        .unwrap();
    s.move_object(&mut Sink::off(), goblins, Zone::Battlefield, Place::Top)
        .unwrap();
    rederive(&mut s, &t).unwrap();

    let policy = RolloutPolicy::new(&t);
    let mut cast = false;
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        if cast && s.stack().is_empty() && d.kind == DecisionKind::Priority {
            break;
        }
        let wanted = if d.kind == DecisionKind::Target {
            (0..d.len()).find(|&i| d.candidates.object(vellum_engine::Choice::at(i)) == Some(elf))
        } else {
            d.candidates.options().position(|opt| match opt {
                Opt::Cast { slot, .. } => !cast && slot == spell,
                Opt::Pass => cast,
                _ => false,
            })
        };
        let choice = match wanted {
            Some(at) => {
                cast = true;
                vellum_engine::Choice::at(at)
            }
            None => policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d),
        };
        let all: Vec<_> = d.candidates.options().collect();
        eprintln!("DBG {:?} {:?} {choice:?} {all:?}", d.kind, d.prompt.purpose);
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    let subtypes = s.derived(elf).subtypes;
    assert!(
        subtypes.contains(t.subtypes(), Subtype::Goblin),
        "{subtypes:?}"
    );
}
