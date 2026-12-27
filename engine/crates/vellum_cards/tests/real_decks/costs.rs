//! Whether a printed card's cost can be paid: a mana ability that sacrifices the only creature
//! another cost needs, and a face-down permanent whose card prints {0} or no mana cost at all.

use vellum_card::Purpose;
use vellum_cards::names::{
    BLOOD_VASSAL, BOGSLITHERS_EMBRACE, CRYPTIC_COAT, DRYAD_ARBOR, ISLAND, JACES_SANCTUM,
    MASTERY_OF_THE_UNSEEN, ORNITHOPTER, PLAINS,
};
use vellum_engine::card::FaceIx;
use vellum_engine::state::{Memo, StackItem};
use vellum_engine::{Choice, DecisionKind, Decklist, Opt, Zone};

use super::{Game, cast, index_of};

/// Blood Vassal must be sacrificed for black mana, leaving nothing to blight. Both
/// Sanctums reduce the full {4}{B} even though the spell itself costs only {1}{B}.
#[test]
fn sacrificing_the_only_blight_candidate_leaves_the_reduced_mana_choice() {
    let deck: &Decklist = &[
        (30, ISLAND),
        (1, BLOOD_VASSAL),
        (2, JACES_SANCTUM),
        (1, BOGSLITHERS_EMBRACE),
    ];
    let mut g = Game::with(deck);
    let island = g.give(g.me, ISLAND, Zone::Battlefield);
    let vassal = g.give(g.me, BLOOD_VASSAL, Zone::Battlefield);
    let target = g.give(g.them, BLOOD_VASSAL, Zone::Battlefield);
    let spell = g.give(g.me, BOGSLITHERS_EMBRACE, Zone::Hand);
    g.give(g.me, JACES_SANCTUM, Zone::Battlefield);
    assert!(!g.offers_cast(spell));
    g.give(g.me, JACES_SANCTUM, Zone::Battlefield);
    assert!(g.offers_cast(spell));

    g.pick(cast(spell));
    g.pick_object(target);
    assert!(g.s.object(island).is_tapped());
    assert_eq!(g.s.object(vassal).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    // The Sanctums can trigger in either order.
    while g.current().kind == DecisionKind::TriggerOrder {
        g.choose(Choice(0));
    }
    for _ in 0..2 {
        g.pass_both();
        assert_eq!(g.current().prompt.purpose, Purpose::Scry);
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(target).zone(), Zone::Exile);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn manifest_and_cloak_allow_a_printed_zero_but_not_an_absent_mana_cost() {
    // Cryptic Coat enables the face with ward. The Plains stay in the library.
    let deck = &[
        (12, PLAINS),
        (1, CRYPTIC_COAT),
        (1, MASTERY_OF_THE_UNSEEN),
        (1, ORNITHOPTER),
        (1, DRYAD_ARBOR),
    ];
    for face in [FaceIx::DOWN, FaceIx::DOWN_WARD] {
        let mut g = Game::with(deck);
        let me = g.me;
        let mastery = g.give(me, MASTERY_OF_THE_UNSEEN, Zone::Battlefield);
        let thopter = g.give(me, ORNITHOPTER, Zone::Battlefield);
        g.s.board().set_face(thopter, face);
        g.s.board().remember(thopter, Memo::Manifested).unwrap();

        let life = g.s.player(me).life();
        assert!(index_of(&g.current(), Opt::TurnFaceUp(thopter)).is_some());
        g.pick(Opt::TurnFaceUp(thopter));
        assert_eq!(g.s.object(thopter).face(), FaceIx::FRONT);
        assert_eq!(g.s.stack().len(), 1);
        assert!(matches!(
            g.s.stack()[0].item,
            StackItem::Triggered { of, .. } if of.source == Some(g.s.object_ref(mastery))
        ));
        assert_eq!(g.s.player(me).life(), life);
        g.pass_both();
        assert_eq!(g.s.player(me).life(), life + 1);

        let arbor = g.give(me, DRYAD_ARBOR, Zone::Battlefield);
        g.s.board().set_face(arbor, face);
        g.s.board().remember(arbor, Memo::Manifested).unwrap();
        assert!(index_of(&g.current(), Opt::TurnFaceUp(arbor)).is_none());
    }
}
