// Generated from the card store by `just card header`: notes go below the end marker.
//! Etrata, Deadly Fugitive {1}{U}{B}
//! Legendary Creature — Vampire Assassin, 1/4
//!
//! Deathtouch
//! Face-down creatures you control have "{2}{U}{B}: Turn this creature face up. If you can't, exile
//! it, then you may cast the exiled card without paying its mana cost."
//! Whenever an Assassin you control deals combat damage to an opponent, cloak the top card of that
//! player's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, FaceDownWay, Manifest, Subject};

/// "An Assassin you control".
const YOUR_ASSASSIN: Filter = Filter::All(&[Filter::Subtype(Subtype::Assassin), yours()]);

pub static CARD: CardDef = Printed::EtrataDeadlyFugitive
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours(), Filter::FaceDown])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(
            &Trigger::deals_damage(Subject::A(YOUR_ASSASSIN), Dealing::Combat, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .effect(&Effect::Manifest(Manifest {
            player: Players::You,
            cards: top_of_library(&Players::ThatPlayer, 1),
            way: FaceDownWay::Cloak,
        })),
    ])
    .grants(&[
        Ability::activated(Cost::mana(mana("{2}{U}{B}"))).effect(&sequence(&[
            turn_face_up(this()),
            if_then(
                Condition::Is(this(), Filter::FaceDown),
                &sequence(&[exile(this()), may_cast_free(you(), those())]),
            ),
        ])),
    ])
    .card();
