//! Playing for ante (CR 407): what each player antes as the game starts, who sees it, which
//! tables can't be played for ante, what becomes of the ante of a player who leaves, and the
//! instructions that move cards into the ante zone and out of it.

use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{LargeCardIx, Seat, SlotId as _};
use crate::facade::state::ZoneKey;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Layout, Opt, Profile,
    Replay, Scratch, Small, State, Step, apply, concede, next,
};
use crate::{COMMANDER_FORMAT, LAND, SHARED_ZONES_FORMAT, SPELL_A};
use vellum_kernel::Misfit;
use vellum_kernel::Number as _;
use vellum_kernel::event::Sink;
use vellum_kernel::format::Format;

static CARDS: CardTable = CardTable::new(&[&LAND, &SPELL_A]);
const DECK: &Decklist = &[(20, "Test Land"), (20, "Test Spell A")];
const LEADER: &Decklist = &[(1, "Test Spell A")];

fn table(format: Format, decks: &[&Decklist]) -> GameTable {
    let mut t = GameTable::for_seats(format, &CARDS, decks, &[]).unwrap();
    t.play_for_ante();
    t
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn answer(t: &GameTable, s: &mut State<Large>, choice: Choice) {
    apply(s, t, &mut Scratch::new(), &mut Replay, choice);
}

/// A game for ante at its first mulligan question.
fn dealt(t: &GameTable, seed: u64) -> State<Large> {
    let mut s = State::<Large>::deal(t, seed, Profile::EXACT).unwrap();
    assert!(s.ante_zone().is_empty(), "anted before the coin flip");
    assert_eq!(decide(t, &mut s).prompt.purpose, Purpose::PlayOrDraw);
    answer(t, &mut s, Choice(0));
    assert_eq!(decide(t, &mut s).prompt.purpose, Purpose::Mulligan);
    s
}

/// CR 800.4n holds for a commander too: that of a player who left stays in the ante zone when
/// the game restarts, while the others go to the command zone.
#[test]
fn a_departed_players_commander_stays_in_the_ante_zone_through_a_restart() {
    let mut t = GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &[DECK; 3], &[LEADER; 3], &[])
        .unwrap();
    t.play_for_ante();
    let mut s = dealt(&t, 2);
    let commander = s.commanders_of(Seat::P1).sorted(|slot| slot)[0];
    s.move_object(&mut Sink::off(), commander, Zone::Ante, Place::Top)
        .unwrap();
    concede(&mut s, &t, &mut Scratch::new(), Seat::P1);
    s.restart(&t, Seat::P0, Bitboard::EMPTY).unwrap();
    s.check_invariants(&t).unwrap();
    assert!(s.ante_zone().contains(commander));
    assert_eq!(s.ante_zone().count(), 2);
    assert_eq!(s.command_zone().count(), 2);
}

/// The one card that `owner` has in the ante zone.
fn anted(s: &State<Large>, owner: Seat) -> <Large as crate::facade::Layout>::Slot {
    let theirs = s
        .in_zone(Zone::Ante)
        .filter(|slot| s.object(slot).owner() == Some(owner));
    assert_eq!(theirs.count(), 1, "{owner:?}");
    theirs.sorted(|slot| slot)[0]
}

fn hash(s: &State<Large>) -> u64 {
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn each_player_antes_the_top_card_of_their_library_before_the_opening_hands() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let before = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    let s = dealt(&t, 3);
    s.check_invariants(&t).unwrap();
    for player in s.players().in_seat_order() {
        let card = anted(&s, player);
        assert_eq!(before.library_cards_from_top(player).next(), Some(card));
        assert_eq!(s.zone(ZoneKey::Of(player, Zone::Hand)).count(), 7);
        assert_eq!(s.library(player).len(), 32);
        for viewer in s.players().in_seat_order() {
            assert!(s.knows(viewer, card), "{viewer:?} can't see {player:?}'s");
        }
    }
}

#[test]
fn a_mulligan_antes_nothing_more() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let mut s = dealt(&t, 5);
    let ante = s.ante_zone();
    let mut mulligans = 0;
    loop {
        let d = decide(&t, &mut s);
        let choice = match d.prompt.purpose {
            Purpose::Mulligan if s.player(d.player).mulligans() < 2 => {
                mulligans += 1;
                Choice(1)
            }
            Purpose::Mulligan | Purpose::PutOnBottom => Choice(0),
            _ => break,
        };
        answer(&t, &mut s, choice);
    }
    assert_eq!(mulligans, 4);
    assert_eq!(s.ante_zone(), ante);
    assert_eq!(ante.count(), 2);
    s.check_invariants(&t).unwrap();
}

#[test]
fn a_player_with_no_library_antes_nothing() {
    let t = table(Format::CONSTRUCTED, &[DECK, &[]]);
    let s = dealt(&t, 1);
    assert_eq!(s.ante_zone().count(), 1);
    anted(&s, Seat::P0);
}

#[test]
fn small_and_the_shared_deck_refuse_a_table_for_ante() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    assert_eq!(
        State::<Small>::deal(&t, 0, Profile::EXACT).err(),
        Some(Misfit::Ante)
    );
    assert_eq!(
        dealt(&t, 0).try_relayout::<Small>(&t).err(),
        Some(Misfit::Ante)
    );

    let shared = table(SHARED_ZONES_FORMAT, &[DECK, &[]]);
    assert_eq!(
        State::<Small>::deal(&shared, 0, Profile::EXACT).err(),
        Some(Misfit::AnteShared)
    );
    assert_eq!(
        State::<Large>::deal(&shared, 0, Profile::EXACT).err(),
        Some(Misfit::AnteShared)
    );
}

#[test]
fn a_game_not_for_ante_antes_nothing() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let s = dealt(&t, 3);
    assert!(s.ante_zone().is_empty());
    for player in s.players().in_seat_order() {
        assert_eq!(s.library(player).len(), 33);
    }
}

#[test]
fn a_copy_of_the_game_keeps_the_ante_zone_and_its_hash_reads_it() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let s = dealt(&t, 3);
    let copy = s.try_relayout::<Large>(&t).unwrap();
    assert_eq!(copy, s);
    assert_eq!(copy.ante_zone(), s.ante_zone());
    assert_eq!(hash(&copy), hash(&s));
}

#[test]
fn a_card_put_back_from_the_ante_zone_leaves_it() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let mut s = dealt(&t, 3);
    let card = anted(&s, Seat::P1);
    s.move_object(&mut Sink::off(), card, Zone::Graveyard, Place::Top)
        .unwrap();
    s.check_invariants(&t).unwrap();
    assert_eq!(s.ante_zone().count(), 1);
    assert_eq!(s.graveyard(Seat::P1), [card]);
}

/// CR 704.5d: "If a token is in a zone other than the battlefield, it ceases to exist."
#[test]
fn a_token_in_the_ante_zone_ceases_to_exist() {
    let t = table(Format::CONSTRUCTED, &[DECK, DECK]);
    let mut s = dealt(&t, 3);
    while decide(&t, &mut s).prompt.purpose == Purpose::Mulligan {
        answer(&t, &mut s, Choice(0));
    }
    let land = t.index_named::<LargeCardIx>("Test Land").unwrap();
    let token = s
        .board()
        .place_token(Seat::P0, land, FaceIx::FRONT, &[])
        .unwrap();
    s.move_object(&mut Sink::off(), token, Zone::Ante, Place::Top)
        .unwrap();
    assert!(s.ante_zone().contains(token));
    // Passing priority has state-based actions checked.
    answer(&t, &mut s, Choice(0));
    decide(&t, &mut s);
    assert_eq!(s.object(token).zone(), Zone::Nowhere);
    assert_eq!(s.ante_zone().count(), 2);
}

/// CR 800.4n: "When a player leaves the game, objects that player owns in the ante zone do not
/// leave the game." They stay through a restart too, while the players still in the game take
/// theirs back into their libraries (CR 728.2).
#[test]
fn a_player_who_leaves_leaves_their_card_in_the_ante_zone() {
    let t = table(Format::CONSTRUCTED, &[DECK; 3]);
    let mut s = dealt(&t, 9);
    let left = anted(&s, Seat::P1);
    concede(&mut s, &t, &mut Scratch::new(), Seat::P1);
    assert_eq!(s.outcome(), None);
    assert!(!s.players().contains(Seat::P1));
    s.check_invariants(&t).unwrap();
    assert_eq!(s.ante_zone().count(), 3);
    assert_eq!(anted(&s, Seat::P1), left);

    s.restart(&t, Seat::P0, Bitboard::EMPTY).unwrap();
    s.check_invariants(&t).unwrap();
    assert_eq!(s.ante_zone().sorted(|slot| slot), [left]);
    assert_eq!(s.object(left).owner(), Some(Seat::P1));
    for viewer in s.players().in_seat_order() {
        assert!(s.knows(viewer, left));
        assert_eq!(s.library(viewer).len(), 40);
    }
    for slot in <Large as crate::facade::Layout>::Slot::all() {
        let object = s.object(slot);
        if object.owner() == Some(Seat::P1) && slot != left {
            assert_eq!(object.zone(), Zone::Nowhere);
        }
    }
}

/// "Remove this card from your deck before playing if you're not playing for ante.", then "{0}:
/// Ante target permanent. If you do, you gain 1 life.", "{0}: You may ante the top card of your
/// library. If you do, you gain 3 life." and "{0}: Ante the top card of your library, then put all
/// other cards you own from the ante into your graveyard."
static DEVICE: CardDef = card(
    "Test Ante Device",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::ONLY_FOR_ANTE,
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::permanent(Filter::Any))
                .effect(&sequence(&[
                    Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(target()))),
                    if_then(if_you_do(), &gain_life(Players::You, 1)),
                ])),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                may(Players::You, &ANTE_TOP),
                if_then(if_you_do(), &gain_life(Players::You, 3)),
            ])),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                ANTE_TOP,
                Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ReturnFromAnte {
                    except: Objects::Those,
                })),
            ])),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
const ANTE_TOP: Effect = Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(top_of_library(
    &Players::You,
    1,
))));

static WITH_DEVICE: CardTable = CardTable::new(&[&LAND, &DEVICE]);
const DEVICE_DECK: &Decklist = &[(39, "Test Land"), (1, "Test Ante Device")];
const LANDS: &Decklist = &[(40, "Test Land")];

type LargeSlot = <Large as Layout>::Slot;

/// A game for ante at the first main phase of player 0, who has the device on the battlefield.
/// Each player has a land in the ante zone.
struct Played {
    t: GameTable,
    s: State<Large>,
    me: Seat,
    them: Seat,
    device: LargeSlot,
}

impl Played {
    fn new() -> Played {
        let mut t = GameTable::for_seats(
            Format::CONSTRUCTED,
            &WITH_DEVICE,
            &[DEVICE_DECK, LANDS],
            &[],
        )
        .unwrap();
        t.play_for_ante();
        let mut s = State::<Large>::deal(&t, 4, Profile::EXACT).unwrap();
        let (me, them) = (Seat::P0, Seat::P1);
        s.board().begin_at(1, me, TurnStep::PrecombatMain);
        let device = LargeSlot::all()
            .find(|&slot| s.name(&t, slot) == DEVICE.name)
            .unwrap();
        s.board().place(device, Zone::Battlefield).unwrap();
        for player in [me, them] {
            let top = s.library_cards_from_top(player).next().unwrap();
            s.board().place(top, Zone::Ante).unwrap();
        }
        Played {
            t,
            s,
            me,
            them,
            device,
        }
    }

    /// A land of `owner`'s on the battlefield.
    fn land(&mut self, owner: Seat) -> LargeSlot {
        let land = self.s.library_cards_from_top(owner).last().unwrap();
        self.s.board().place(land, Zone::Battlefield).unwrap();
        land
    }

    fn decide(&mut self) -> Decision<Large> {
        decide(&self.t, &mut self.s)
    }

    fn pick(&mut self, matching: impl Fn(&Opt<Large>) -> bool) {
        let d = self.decide();
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c).as_ref().is_some_and(&matching))
            .expect("the option is offered");
        answer(&self.t, &mut self.s, choice);
    }

    /// Activates the device's ability `index`, aimed at `target` if it asks for one, and has
    /// both players pass.
    fn activate(&mut self, index: u8, target: Option<LargeSlot>) {
        let device = self.device;
        self.pick(|option| {
            *option
                == Opt::Activate {
                    slot: device,
                    ability: ObjectAbility::own(index),
                }
        });
        if let Some(target) = target {
            let d = self.decide();
            assert_eq!(d.kind, DecisionKind::Target);
            let aimed = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.object(c) == Some(target))
                .expect("the permanent is a legal target");
            answer(&self.t, &mut self.s, aimed);
        }
        while !self.s.stack().is_empty() {
            if self.decide().kind != DecisionKind::Priority {
                return;
            }
            self.pick(|option| *option == Opt::Pass);
        }
        self.decide();
        self.s.check_invariants(&self.t).unwrap();
    }

    fn life(&self) -> i64 {
        self.s.player(self.me).life().to_i64()
    }
}

/// CR 407.3: "When not playing for ante, players can’t include these cards in their decks or
/// sideboards".
#[test]
fn a_game_not_for_ante_refuses_a_card_only_for_ante() {
    let in_a_deck: (&[&Decklist], &[&Decklist]) = (&[LANDS, DEVICE_DECK], &[]);
    let in_a_sideboard: (&[&Decklist], &[&Decklist]) =
        (&[LANDS, LANDS], &[&[(1, "Test Ante Device")]]);
    for (decks, sideboards) in [in_a_deck, in_a_sideboard] {
        let mut t =
            GameTable::for_seats(Format::CONSTRUCTED, &WITH_DEVICE, decks, sideboards).unwrap();
        assert!(t.needs_ante());
        assert_eq!(
            State::<Small>::deal(&t, 0, Profile::EXACT).err(),
            Some(Misfit::NeedsAnte)
        );
        assert_eq!(
            State::<Large>::deal(&t, 0, Profile::EXACT).err(),
            Some(Misfit::NeedsAnte)
        );
        t.play_for_ante();
        assert!(!t.needs_ante());
        assert!(State::<Large>::deal(&t, 0, Profile::EXACT).is_ok());
    }
}

/// CR 407.4: "The owner of an object is the only player who can ante that object."
#[test]
fn nobody_antes_an_object_they_dont_own() {
    let mut g = Played::new();
    let (mine, theirs) = (g.land(g.me), g.land(g.them));
    let (life, before) = (g.life(), g.s.ante_zone().count());

    g.activate(1, Some(theirs));
    assert_eq!(g.s.object(theirs).zone(), Zone::Battlefield);
    assert_eq!(g.s.ante_zone().count(), before);
    assert_eq!(g.life(), life, "it was not anted, so \"if you do\" fails");

    g.activate(1, Some(mine));
    assert_eq!(g.s.object(mine).zone(), Zone::Ante);
    assert_eq!(g.s.object(mine).owner(), Some(g.me));
    assert_eq!(g.life(), life + 1);
}

#[test]
fn an_optional_ante_is_asked_only_while_the_library_has_a_card() {
    let mut g = Played::new();
    while g.s.library(g.me).len() > 1 {
        let top = g.s.library_cards_from_top(g.me).next().unwrap();
        g.s.board().place(top, Zone::Exile).unwrap();
    }
    let life = g.life();
    let top = g.s.library_cards_from_top(g.me).next().unwrap();
    g.activate(2, None);
    assert_eq!(g.decide().kind, DecisionKind::YesNo);
    g.pick(|option| *option == Opt::Yes);
    g.decide();
    assert_eq!(g.s.object(top).zone(), Zone::Ante);
    assert_eq!(g.life(), life + 3);

    g.activate(2, None);
    assert_eq!(g.decide().kind, DecisionKind::Priority, "nothing to ante");
    assert_eq!(g.life(), life + 3);
}

#[test]
fn the_other_cards_a_player_owns_come_back_from_the_ante_zone() {
    let mut g = Played::new();
    let (mine, theirs) = (anted(&g.s, g.me), anted(&g.s, g.them));
    let top = g.s.library_cards_from_top(g.me).next().unwrap();
    g.activate(3, None);
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(top).zone(), Zone::Ante);
    assert_eq!(g.s.object(theirs).zone(), Zone::Ante);
}
