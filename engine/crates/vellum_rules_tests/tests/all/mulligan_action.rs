//! "Any time you could mulligan and this card is in your hand, you may exile all the cards from your
//! hand, then draw that many cards" ([CR 103.5b]).
//!
//! [CR 103.5b]: https://yawgatog.com/resources/magic-rules/#R1035b

use vellum_card::prelude::*;
use vellum_kernel::format::Format;

use super::{LAND, decide, table};
use crate::facade::ids::Seat;
use crate::facade::state::ZoneKey;
use crate::facade::{
    CardTable, Decision, DecisionKind, Decklist, GameTable, Opt, Profile, Replay, Scratch, State,
    apply,
};

static POWDER: CardDef = card(
    "Test Powder",
    &[Face::EMPTY
        .cost(mana("{3}"))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::any_time_you_could_mulligan(&sequence(&[
            exile(hand_of(&you())),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ]))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &POWDER]);
const POWDERS: &Decklist = &[(40, POWDER.name)];
const LANDS: &Decklist = &[(40, LAND.name)];

struct Game {
    t: GameTable,
    s: State,
}

impl Game {
    /// A game in which the starting player's deck is all powders and the other's all lands, at the
    /// first mulligan declaration.
    fn new() -> (Game, Seat) {
        (0..64)
            .find_map(|seed| Game::seeded(seed, POWDERS))
            .expect("a seed that starts the first seat")
    }

    /// The game of this seed in which the first seat plays `deck`, if that seat starts.
    fn seeded(seed: u64, deck: &Decklist) -> Option<(Game, Seat)> {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, LANDS]).unwrap();
        let s = State::new(&t, seed, Profile::EXACT).unwrap();
        let mut game = Game { t, s };
        game.pick(Opt::Play);
        (game.s.turn().starting_player() == Seat::P0).then_some((game, Seat::P0))
    }

    fn decide(&mut self) -> Decision {
        decide(&self.t, &mut self.s)
    }

    fn pick(&mut self, wanted: Opt) {
        self.pick_where(|option| option == wanted);
    }

    /// Uses the powder the declaration offers.
    fn use_powder(&mut self) {
        self.pick_where(|option| matches!(option, Opt::Object(_)));
    }

    fn pick_where(&mut self, wanted: impl Fn(Opt) -> bool) {
        let d = self.decide();
        let choice = (0..d.len() as u16)
            .map(crate::facade::Choice)
            .find(|&c| d.candidates.option(c).is_some_and(&wanted))
            .unwrap_or_else(|| panic!("not offered in {d:?}"));
        apply(
            &mut self.s,
            &self.t,
            &mut Scratch::new(),
            &mut Replay,
            choice,
        );
    }

    fn count(&self, player: Seat, zone: Zone) -> u32 {
        self.s.zone(ZoneKey::Of(player, zone)).count()
    }

    /// Who declares next.
    fn declaring(&mut self) -> Seat {
        let d = self.decide();
        assert_eq!(d.kind, DecisionKind::KeepOrMulligan, "{d:?}");
        d.player
    }
}

/// The player declares again at once, may use another such card, and has taken no mulligan. The
/// other player's hand has no such card, so they are offered none.
#[test]
fn the_hand_is_exiled_and_as_many_cards_drawn() {
    let (mut game, me) = Game::new();
    for used in 1..=2 {
        game.use_powder();
        assert_eq!(game.declaring(), me);
        assert_eq!(game.count(me, Zone::Hand), 7);
        assert_eq!(game.count(me, Zone::Exile), 7 * used);
        assert_eq!(game.s.player(me).mulligans(), 0);
    }
    game.pick(Opt::Keep);
    assert_ne!(game.declaring(), me);
    assert_eq!(game.decide().len(), 2);
    game.pick(Opt::Keep);
    assert_eq!(game.count(me, Zone::Hand), 7);
    assert_eq!(game.decide().kind, DecisionKind::Priority);
}

/// After a mulligan the hand is six cards, once one of the seven is on the bottom, so the player
/// exiles six and draws six. They owe no card for that mulligan again when they keep, and two for
/// the next. Cards that are all alike go to the bottom without a question.
#[test]
fn the_cards_of_a_mulligan_go_to_the_bottom_first() {
    for again in [false, true] {
        let (mut game, me) = Game::new();
        game.pick(Opt::Mulligan);
        game.pick(Opt::Keep);
        game.use_powder();
        assert_eq!(game.declaring(), me);
        assert_eq!(game.count(me, Zone::Hand), 6);
        assert_eq!(game.count(me, Zone::Exile), 6);
        if again {
            game.pick(Opt::Mulligan);
            assert_eq!(game.declaring(), me);
            assert_eq!(game.count(me, Zone::Hand), 7);
            assert_eq!(game.count(me, Zone::Exile), 6);
            game.pick(Opt::Keep);
        } else {
            game.pick(Opt::Keep);
        }
        assert_eq!(game.decide().kind, DecisionKind::Priority);
        assert_eq!(game.count(me, Zone::Hand), if again { 5 } else { 6 });
    }
}

/// A player who is to use their only such card can't put it on the bottom first. The lands left are
/// alike, so nothing is asked about which of them goes there.
#[test]
fn the_card_used_is_not_put_on_the_bottom() {
    const FEW: &Decklist = &[(34, LAND.name), (6, POWDER.name)];
    let mut tried = 0;
    for (mut game, me) in (0..200).filter_map(|seed| Game::seeded(seed, FEW)) {
        game.pick(Opt::Mulligan);
        game.pick(Opt::Keep);
        let hand = super::fixture_slots(game.s.zone(ZoneKey::Of(me, Zone::Hand)));
        let powders: Vec<_> = hand
            .filter(|&slot| game.s.definition_name(&game.t, slot) == POWDER.name)
            .collect();
        let [_] = powders[..] else { continue };
        tried += 1;
        game.use_powder();
        assert_eq!(game.declaring(), me);
        assert_eq!(game.count(me, Zone::Exile), 6);
    }
    assert!(tried > 0);
}

/// A game with no such card offers a keep and a mulligan alone.
#[test]
fn no_other_card_is_offered() {
    let t = table([super::MIXED, super::MIXED]);
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let _ = decide(&t, &mut s);
    apply(
        &mut s,
        &t,
        &mut Scratch::new(),
        &mut Replay,
        crate::facade::Choice(0),
    );
    assert_eq!(decide(&t, &mut s).len(), 2);
}
