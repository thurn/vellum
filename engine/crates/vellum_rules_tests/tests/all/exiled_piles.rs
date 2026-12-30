//! "Look at the top three cards of your library. Exile any number of them in a face-down pile and
//! the rest in a face-up pile. An opponent chooses one of those piles. Put that pile into your
//! hand" ([`vellum_card::Taken::ExiledFaceDownPile`]), done twice by one permanent, whose first pile
//! stays in exile.

use vellum_card::effect::build::you;
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Cost, Effect, Face, LibraryRest, ObjectAbility, Players,
    Purpose, Taken, Types,
};
use vellum_kernel::memos::LinkKind;

use super::LAND;
use super::cast::Game;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, observe};

static SPLITTER: CardDef = vellum_card::definition::card(
    "Test Splitter",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ExiledFaceDownPile {
                chooser: &Players::EachOpponent,
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SPLITTER]);
const DECK: &Decklist = &[(30, LAND.name), (1, SPLITTER.name)];

/// The question which pile to choose shows the cards linked to the permanent. The pile left in exile
/// by an earlier look is none of them, and its face-down card stays unknown to the opponent.
#[test]
fn a_second_look_asks_about_its_own_piles_alone() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let splitter = g.give(g.me, SPLITTER.name, Zone::Battlefield);
    let source = g.s.object_ref(splitter);
    for left_before in [0, 1] {
        let hand = |g: &Game| g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();
        let before = hand(&g);
        g.pick(Opt::Activate {
            slot: splitter,
            ability: ObjectAbility::Own(AbilityIx::new(0)),
        });
        g.pass_both();
        assert_eq!(g.current().prompt.purpose, Purpose::Separate);
        // The three lands are alike, so one of them is offered for all.
        let d = g.current();
        let down = (0..d.len())
            .find_map(|at| match d.candidates.option(Choice(at as u16)) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            })
            .expect("a card to put into the face-down pile");
        g.pick(Opt::Object(down));
        g.pick(Opt::Done);
        let d = g.current();
        assert_eq!((d.player, d.prompt.purpose), (g.them, Purpose::ExiledPiles));
        assert_eq!(d.about.count(), 1);
        // The position in which the question is asked, as the opponent sees it.
        let asked = observe(&g.s, &g.t, &mut g.x, g.them);
        let linked = asked.shown().linked(LinkKind::ExiledWith, source);
        assert_eq!(linked.count(), 3);
        assert_eq!(asked.shown().in_zone(Zone::Exile).count(), 3 + left_before);
        // The opponent gives the face-up pile, so the face-down card stays.
        g.pick(Opt::Number(1));
        g.current();
        assert_eq!(hand(&g), before + 2);
        assert!(g.s.linked(LinkKind::ExiledWith, source).is_empty());
        assert!(g.s.object(down).zone() == Zone::Exile && g.s.object(down).face().is_face_down());
        assert!(!g.s.who_knows(down).contains(g.them));
        assert!(g.s.who_knows(down).contains(g.me));
    }
}
