// Generated from the card store by `just card header`: notes go below the end marker.
//! Nelly Borca, Impulsive Accuser {2}{R}{W}
//! Legendary Creature — Human Detective, 2/4
//!
//! Vigilance
//! Whenever Nelly Borca attacks, suspect target creature. Then goad all suspected creatures. (A
//! suspected creature has menace and can't block.)
//! Whenever one or more creatures an opponent controls deal combat damage to one or more of your
//! opponents, you and the controller of those creatures each draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;

pub static CARD: CardDef = Printed::NellyBorcaImpulsiveAccuser
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                    target(),
                ))),
                goad(permanents(Filter::All(&[creature(), Filter::Suspected]))),
            ])),
        Ability::triggered(&Trigger::sources_damage_players(
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            Players::EachOpponent,
            Dealing::Combat,
        ))
        .effect(&sequence(&[draw(you(), 1), draw(that_player(), 1)])),
    ])
    .card();
