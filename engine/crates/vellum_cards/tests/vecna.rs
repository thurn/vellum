//! The Book of Vile Darkness's Vecna token takes the triggered abilities of the cards exiled to
//! create it, and Meteor Swarm's X is limited by the damage it divides.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, CardDef, Face, ManaCost, ObjectAbility, Players, Supertypes, Trigger, Types,
};
use vellum_card_names::names;
use vellum_cards::CARDS;
use vellum_engine::ids::{Seat, Slot};
use vellum_engine::{
    CardTable, Choice, Decision, DecisionKind, Format, GameTable, Opt, Profile, Replay, Scratch,
    State, Step, TurnStep, Zone, apply, next, rederive,
};

/// Stands in for Hand of Vecna, which the Book's cost names: it gains 1 life as each of its
/// controller's combats begins.
static HAND: CardDef = vellum_card::definition::card(
    "Hand of Vecna",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .supertypes(Supertypes::LEGENDARY)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::You,
        ))
        .effect(&gain_life(you(), 1))])],
);

static CREATURE: CardDef = vellum_card::definition::card(
    "Vecna Test Creature",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

struct Game {
    table: GameTable,
    state: State,
    scratch: Scratch,
}

impl Game {
    /// A game at P0's first main phase whose library holds `copies` of each named card.
    fn new(names: &[(u8, &'static str)]) -> Game {
        let mut cards: Vec<&'static CardDef> = vec![&HAND, &CREATURE];
        cards.extend(CARDS.cards().iter().copied().filter(|card| {
            names.iter().any(|&(_, name)| card.name == name) && card.name != HAND.name
        }));
        let cards: &'static [&'static CardDef] = Box::leak(cards.into_boxed_slice());
        let cards: &'static CardTable = Box::leak(Box::new(CardTable::new(cards)));
        let deck: &'static [(u8, &'static str)] = Box::leak(names.to_vec().into_boxed_slice());
        let table =
            GameTable::with_sideboards(Format::constructed(), cards, [deck, deck], [&[], &[]])
                .expect("the table builds");
        let state = State::deal(&table, 1, Profile::EXACT).expect("the game deals");
        let mut game = Game {
            table,
            state,
            scratch: Scratch::new(),
        };
        loop {
            let d = game.decide();
            if d.kind == DecisionKind::Priority
                && d.player == Seat::P0
                && game.state.turn().step() == TurnStep::PrecombatMain
            {
                return game;
            }
            game.choose(Choice(0));
        }
    }

    fn decide(&mut self) -> Decision {
        match next(&mut self.state, &self.table, &mut self.scratch, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }

    fn choose(&mut self, choice: Choice) {
        apply(
            &mut self.state,
            &self.table,
            &mut self.scratch,
            &mut Replay,
            choice,
        );
    }

    /// Moves a card of P0's from the library, or finds it where it already is.
    fn give(&mut self, name: &str, to: Zone) -> Slot {
        let slot = (self.state.library(Seat::P0).iter().copied())
            .find(|&slot| self.state.definition_name(&self.table, slot) == name)
            .unwrap_or_else(|| panic!("no {name} left in the library"));
        self.state.board().place(slot, to).expect("the card moves");
        rederive(&mut self.state, &self.table).expect("rederives");
        slot
    }

    /// Passes priority and takes the first option of every other choice until `player` has
    /// priority in `step` of their turn with an empty stack.
    fn advance_to(&mut self, player: Seat, step: TurnStep) {
        for _ in 0..300 {
            let d = self.decide();
            if d.kind == DecisionKind::Priority {
                if d.player == player
                    && self.state.turn().active() == player
                    && self.state.turn().step() == step
                    && self.state.stack().is_empty()
                    && self.state.triggers().is_empty()
                {
                    return;
                }
                let pass = (d.candidates.options())
                    .position(|opt| matches!(opt, Opt::Pass))
                    .expect("may pass");
                self.choose(Choice::at(pass));
            } else {
                self.choose(Choice(0));
            }
        }
        panic!("never reached {step:?}");
    }

    fn permanents_named(&self, name: &str) -> usize {
        (self.state.battlefield().iter())
            .filter(|&&slot| self.state.permanent_name(&self.table, slot) == name)
            .count()
    }
}

#[test]
fn vecna_has_the_triggered_abilities_of_the_exiled_cards() {
    let mut game = Game::new(&[
        (4, names::THE_BOOK_OF_VILE_DARKNESS),
        (4, names::EYE_OF_VECNA),
        (4, HAND.name),
        (20, CREATURE.name),
    ]);
    let book = game.give(names::THE_BOOK_OF_VILE_DARKNESS, Zone::Battlefield);
    game.give(names::EYE_OF_VECNA, Zone::Battlefield);
    game.give(HAND.name, Zone::Battlefield);
    let life = game.state.player(Seat::P0).life();
    let d = game.decide();
    let activate = (d.candidates.options())
        .position(|opt| {
            matches!(opt, Opt::Activate { slot, ability: ObjectAbility::Own(_) } if slot == book)
        })
        .expect("the Book's ability can be activated");
    game.choose(Choice::at(activate));
    game.advance_to(Seat::P0, TurnStep::PrecombatMain);
    assert_eq!(game.permanents_named("Vecna"), 1);
    // The Eye's "when this enters" ability is Vecna's: a card drawn and 2 life lost.
    assert_eq!(game.state.player(Seat::P0).life(), life - 2);
    // The Hand's "beginning of combat" ability is Vecna's too.
    game.advance_to(Seat::P0, TurnStep::PostcombatMain);
    assert_eq!(game.state.player(Seat::P0).life(), life - 1);
    // So is the Book's end step ability: 2 life was lost this turn.
    game.advance_to(Seat::P1, TurnStep::PrecombatMain);
    assert_eq!(game.permanents_named("Zombie Token"), 1);
}

#[test]
fn meteor_swarm_x_is_no_more_than_the_damage_it_divides() {
    let mut game = Game::new(&[
        (4, names::METEOR_SWARM),
        (20, names::MOUNTAIN),
        (20, CREATURE.name),
    ]);
    for _ in 0..12 {
        game.give(names::MOUNTAIN, Zone::Battlefield);
    }
    for _ in 0..10 {
        game.give(CREATURE.name, Zone::Battlefield);
    }
    let meteor = game.give(names::METEOR_SWARM, Zone::Hand);
    let d = game.decide();
    let cast = (d.candidates.options())
        .position(|opt| matches!(opt, Opt::Cast { slot, .. } if slot == meteor))
        .expect("Meteor Swarm can be cast");
    game.choose(Choice::at(cast));
    let d = game.decide();
    let most = (d.candidates.options())
        .filter_map(|opt| match opt {
            Opt::Number(x) => Some(x),
            _ => None,
        })
        .max();
    assert_eq!(most, Some(8), "{:?}", d.kind);
}
