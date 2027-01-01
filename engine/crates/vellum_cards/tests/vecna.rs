//! The Book of Vile Darkness's Vecna token takes the triggered abilities of the cards exiled to
//! create it, and so does each copy of that token. Meteor Swarm's X is limited by the damage it divides.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, CardDef, Face, ManaCost, ObjectAbility, Players, Supertypes, Trigger, Types,
};
use vellum_card_names::names;
use vellum_cards::CARDS;
use vellum_engine::ids::{Seat, Slot};
use vellum_engine::memos::LinkKind;
use vellum_engine::state::Memo;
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

    /// Casts the card in `slot` for P0, taking the first option of each choice but a target or an
    /// object to copy, which is `object`, and resolves it with everything it triggers.
    fn cast(&mut self, slot: Slot, object: Slot) {
        let d = self.decide();
        let cast = (d.candidates.options())
            .position(|opt| matches!(opt, Opt::Cast { slot: card, .. } if card == slot))
            .expect("the card can be cast");
        self.choose(Choice::at(cast));
        for _ in 0..100 {
            let d = self.decide();
            if d.kind == DecisionKind::Priority {
                if self.state.stack().is_empty() && self.state.triggers().is_empty() {
                    return;
                }
                let pass = (d.candidates.options())
                    .position(|opt| matches!(opt, Opt::Pass))
                    .expect("may pass");
                self.choose(Choice::at(pass));
            } else {
                let named = (0..d.len()).map(Choice::at).find(|&choice| {
                    d.candidates.object(choice) == Some(object)
                        || d.candidates.option(choice) == Some(Opt::Object(object))
                });
                self.choose(named.unwrap_or(Choice(0)));
            }
        }
        panic!("the spell never resolved");
    }

    /// Creates Vecna with the Book, and returns the token once its enters ability has resolved.
    fn create_vecna(&mut self) -> Slot {
        let book = self.give(names::THE_BOOK_OF_VILE_DARKNESS, Zone::Battlefield);
        self.give(names::EYE_OF_VECNA, Zone::Battlefield);
        self.give(HAND.name, Zone::Battlefield);
        let d = self.decide();
        let activate = (d.candidates.options())
            .position(|opt| {
                matches!(opt, Opt::Activate { slot, ability: ObjectAbility::Own(_) } if slot == book)
            })
            .expect("the Book's ability can be activated");
        self.choose(Choice::at(activate));
        self.advance_to(Seat::P0, TurnStep::PrecombatMain);
        (self.state.battlefield().iter().copied())
            .find(|&slot| self.state.permanent_name(&self.table, slot) == "Vecna")
            .expect("the Book creates Vecna")
    }

    fn life(&self) -> i16 {
        self.state.player(Seat::P0).life()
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
    let life = game.life();
    game.create_vecna();
    assert_eq!(game.permanents_named("Vecna"), 1);
    // The Eye's "when this enters" ability is Vecna's: a card drawn and 2 life lost.
    assert_eq!(game.life(), life - 2);
    // The Hand's "beginning of combat" ability is Vecna's too.
    game.advance_to(Seat::P0, TurnStep::PostcombatMain);
    assert_eq!(game.life(), life - 1);
    // So is the Book's end step ability: 2 life was lost this turn.
    game.advance_to(Seat::P1, TurnStep::PrecombatMain);
    assert_eq!(game.permanents_named("Zombie Token"), 1);
}

/// A game in which P0 has created Vecna and holds `spell`, with the lands to cast it.
fn vecna_and(spell: &'static str) -> (Game, Slot, Slot) {
    let mut game = Game::new(&[
        (4, names::THE_BOOK_OF_VILE_DARKNESS),
        (4, names::EYE_OF_VECNA),
        (4, HAND.name),
        (4, spell),
        (4, names::MIRRORWEAVE),
        (20, names::ISLAND),
        (10, CREATURE.name),
    ]);
    for _ in 0..8 {
        game.give(names::ISLAND, Zone::Battlefield);
    }
    let card = game.give(spell, Zone::Hand);
    let vecna = game.create_vecna();
    (game, card, vecna)
}

/// Vecna's abilities are copiable values of the token (the ruling on The Book of Vile Darkness), so
/// a card that enters as a copy of it and a token that is a copy of it both have them.
#[test]
fn a_copy_of_vecna_has_the_triggered_abilities_of_the_exiled_cards() {
    for spell in [names::SPARK_DOUBLE, names::IRENICUSS_VILE_DUPLICATION] {
        let (mut game, card, vecna) = vecna_and(spell);
        let life = game.life();
        game.cast(card, vecna);
        assert_eq!(game.permanents_named("Vecna"), 2, "{spell}");
        // The copy has the Eye's enters ability as it enters.
        assert_eq!(game.life(), life - 2, "{spell}");
        // Each has the Hand's ability, and each the Book's.
        game.advance_to(Seat::P0, TurnStep::PostcombatMain);
        assert_eq!(game.life(), life, "{spell}");
        game.advance_to(Seat::P1, TurnStep::PrecombatMain);
        assert_eq!(game.permanents_named("Zombie Token"), 2, "{spell}");
    }
}

#[test]
fn a_creature_that_becomes_a_copy_of_a_copy_of_vecna_has_its_triggered_abilities() {
    let (mut game, card, vecna) = vecna_and(names::IRENICUSS_VILE_DUPLICATION);
    game.cast(card, vecna);
    let copy = (game.state.battlefield().iter().copied())
        .find(|&slot| slot != vecna && game.state.permanent_name(&game.table, slot) == "Vecna")
        .expect("the copy of Vecna");
    game.give(CREATURE.name, Zone::Battlefield);
    let weave = game.give(names::MIRRORWEAVE, Zone::Hand);
    let life = game.life();
    game.cast(weave, copy);
    assert_eq!(game.permanents_named("Vecna"), 3);
    game.advance_to(Seat::P0, TurnStep::PostcombatMain);
    assert_eq!(game.life(), life + 3);
}

/// The cards that a permanent's own ability exiled are no part of its copiable values, so a copy of
/// Dark Impostor has exiled nothing, even in a game with Vecna.
#[test]
fn a_copy_of_a_card_that_exiles_shares_nothing_it_exiled() {
    let mut game = Game::new(&[
        (4, names::THE_BOOK_OF_VILE_DARKNESS),
        (4, names::DARK_IMPOSTOR),
        (4, names::SPARK_DOUBLE),
        (20, names::ISLAND),
        (10, CREATURE.name),
    ]);
    for _ in 0..4 {
        game.give(names::ISLAND, Zone::Battlefield);
    }
    let impostor = game.give(names::DARK_IMPOSTOR, Zone::Battlefield);
    let exiled = game.give(CREATURE.name, Zone::Exile);
    let link = Memo::linked(LinkKind::ExiledWith, game.state.object_ref(impostor));
    (game.state.board().remember(exiled, link)).expect("the memo fits");
    let double = game.give(names::SPARK_DOUBLE, Zone::Hand);
    game.cast(double, impostor);
    assert_eq!(game.permanents_named(names::DARK_IMPOSTOR), 2);
    let exiled_with = |slot| (game.state).exiled_with(&game.table, game.state.object_ref(slot));
    assert!(exiled_with(impostor).contains(exiled));
    assert!(exiled_with(double).is_empty());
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
