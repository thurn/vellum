//! Playing the cards of other players' graveyards as though they were in one's own
//! ([`Governed::PlayOtherGraveyardsAsYours`], CR 609.4), while other players can't play cards from
//! their own ([`Governed::PlayFromZone`]), with a test-only spell that says what Shaman's Trance does.

use vellum_card::effect::build::{change_rule, gain_life, sequence, you};
use vellum_card::prelude::{card, mana};
use vellum_card::{Duration, Governed, Players, RuleChange, When, ZoneSet};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, CastingOption, CostPart, Face, Types};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};

static TRANCE: CardDef = card(
    "Test Trance",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::PlayFromZone {
                        zones: ZoneSet::GRAVEYARD,
                    },
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::PlayOtherGraveyardsAsYours,
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])],
);
/// "You gain 1 life. Flashback {0}."
static FLASHBACK: CardDef = card(
    "Test Flashback",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
        .casting(&[CastingOption::Flashback {
            cost: mana("{0}"),
            parts: &[],
        }])],
);
/// "You gain 1 life. Escape—{0}, Exile two other cards from your graveyard."
static ESCAPE: CardDef = card(
    "Test Escape",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
        .casting(&[CastingOption::Escape {
            cost: mana("{0}"),
            parts: &[CostPart::exile_other(
                2,
                Zone::Graveyard,
                vellum_card::Filter::Any,
            )],
        }])],
);
/// An instant with no way to be cast from a graveyard.
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "You may play lands from your graveyard."
static CRUCIBLE: CardDef = card(
    "Test Crucible",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TRANCE, &FLASHBACK, &ESCAPE, &PLAIN, &CRUCIBLE]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (6, "Test Trance"),
    (6, "Test Flashback"),
    (6, "Test Escape"),
    (6, "Test Plain"),
    (6, "Test Crucible"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// `player` has priority and casts and resolves the spell. An instant left in each hand keeps the
/// turn from passing by itself.
fn trance(g: &mut Game, player: Seat) {
    g.give(g.me, "Test Plain", Zone::Hand);
    g.give(g.them, "Test Plain", Zone::Hand);
    let spell = g.give(player, "Test Trance", Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.decide();
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    (0..d.len()).any(|i| {
        matches!(d.candidates.option(Choice::at(i)),
            Some(Opt::Cast { slot: s, .. } | Opt::PlayLand(s)) if s == slot)
    })
}

/// The first cast that is offered of the card in `slot`.
fn cast_of(g: &mut Game, slot: Slot) -> Opt {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .find(|opt| matches!(opt, Opt::Cast { slot: s, .. } if *s == slot))
        .expect("the card can be cast")
}

/// Flashback reaches an opponent's card, a card with no way to be cast from a graveyard stays there,
/// and the opponent may no longer use their own, though I may use mine.
#[test]
fn flashback_casts_a_card_from_an_opponents_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, "Test Flashback", Zone::Graveyard);
    let mine = g.give(me, "Test Flashback", Zone::Graveyard);
    let plain = g.give(them, "Test Plain", Zone::Graveyard);
    g.decide();
    assert!(!offers(&mut g, theirs) && offers(&mut g, mine));
    assert!(castable_from_graveyard(&g.s, &g.t, them).contains(theirs));

    trance(&mut g, me);
    assert!(offers(&mut g, theirs) && offers(&mut g, mine) && !offers(&mut g, plain));
    let playable = castable_from_graveyard(&g.s, &g.t, me);
    assert!(playable.contains(theirs) && playable.contains(mine) && !playable.contains(plain));
    assert!(castable_from_graveyard(&g.s, &g.t, them).is_empty());

    let option = cast_of(&mut g, theirs);
    g.pick(option);
    g.pass_both();
    g.decide();
    assert_eq!(g.s.player(me).life(), 21);
    // Flashback exiles the card, which is still its owner's.
    assert_eq!(g.s.object(theirs).zone(), Zone::Exile);
    assert_eq!(g.s.object(theirs).owner(), Some(them));

    // The effects end with the turn.
    let later = g.give(them, "Test Flashback", Zone::Graveyard);
    while g.s.turn().active() == me {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    assert!(!castable_from_graveyard(&g.s, &g.t, me).contains(later));
    assert!(castable_from_graveyard(&g.s, &g.t, them).contains(later));
}

/// "This applies only to the stated action.": escape is paid for with cards of my own graveyard.
#[test]
fn a_cost_takes_no_card_of_an_opponents_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, "Test Escape", Zone::Graveyard);
    for _ in 0..3 {
        g.give(them, "Test Plain", Zone::Graveyard);
    }
    trance(&mut g, me);
    // The spell itself is the one card of my graveyard.
    assert!(!offers(&mut g, theirs));
    g.give(me, "Test Plain", Zone::Graveyard);
    assert!(offers(&mut g, theirs));
    let option = cast_of(&mut g, theirs);
    g.pick(option);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert!(g.s.zone(ZoneKey::Of(me, Zone::Graveyard)).is_empty());
    assert_eq!(g.s.zone(ZoneKey::Of(them, Zone::Graveyard)).count(), 3);
}

/// "You may play lands from your graveyard" reaches an opponent's land, which enters under my control.
/// Without such a permission no land there may be played.
#[test]
fn a_permission_for_lands_reaches_an_opponents_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let land = g.give(them, "Test Land", Zone::Graveyard);
    trance(&mut g, me);
    assert!(!offers(&mut g, land));
    g.give(me, "Test Crucible", Zone::Battlefield);
    assert!(offers(&mut g, land));
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.controller(land), me);
    assert_eq!(g.s.object(land).owner(), Some(them));
}

/// In the other player's turn their lands and flashback stop, and the cards of my graveyard are not
/// theirs to play.
#[test]
fn an_opponent_cant_play_cards_from_their_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, "Test Crucible", Zone::Battlefield);
    let land = g.give(them, "Test Land", Zone::Graveyard);
    let spell = g.give(them, "Test Flashback", Zone::Graveyard);
    let mine = g.give(me, "Test Flashback", Zone::Graveyard);
    g.give(me, "Test Plain", Zone::Hand);
    g.give(them, "Test Plain", Zone::Hand);
    g.main(them);
    assert!(offers(&mut g, land) && offers(&mut g, spell));
    g.pick(Opt::Pass);
    trance(&mut g, me);
    // The active player has priority once the spell has resolved.
    assert_eq!(g.current().player, them);
    assert!(![land, spell, mine].into_iter().any(|s| offers(&mut g, s)));
}
