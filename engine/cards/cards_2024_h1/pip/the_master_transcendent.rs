// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master, Transcendent {1}{B}{G}{U}
//! Legendary Artifact Creature — Mutant, 2/4
//!
//! When The Master enters, target player gets two rad counters.
//! {T}: Put target creature card in a graveyard that was milled this turn onto the battlefield
//! under your control. It's a green Mutant with base power and toughness 3/3. (It loses its other
//! colors and creature types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It's a green Mutant with base power and toughness 3/3."
static AS_MUTANT: PutOnto = PutOnto {
    changed: &[
        Modification::SetColors(Colors::GREEN),
        Modification::SetSubtype(Subtype::Mutant),
        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
    ],
    ..onto_battlefield_under(target(), Players::You)
};

pub static CARD: CardDef = Printed::TheMasterTranscendent
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&add_player_counters(target_player(), CounterKind::Rad, 2)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::GraveArrival(GraveArrival::Milled),
                ]),
            ))
            .effect(&put_onto_battlefield(&AS_MUTANT)),
    ])
    .card();
