// Generated from the card store by `just card header`: notes go below the end marker.
//! Duelist's Flame {X}{R}{R}
//! Instant
//!
//! Until end of turn, target blocked creature you control gets +X/+0 and gains trample and
//! "Whenever this creature deals combat damage to a player, look at that many cards from the top of
//! your library. Exile up to one nonland card from among them and put the rest on the bottom of
//! your library in a random order. You may cast the exiled card without paying its mana cost."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const EXILE_A_NONLAND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: nonland(),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::DuelistsFlame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours(), Filter::Blocked]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0)),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: carried(),
            take: Taken::Choose(&EXILE_A_NONLAND),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        },
        may_cast_free(you(), those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
