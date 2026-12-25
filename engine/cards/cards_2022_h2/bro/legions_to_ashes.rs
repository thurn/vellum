// Generated from the card store by `just card header`: notes go below the end marker.
//! Legions to Ashes {1}{W}{B}
//! Sorcery
//!
//! Exile target nonland permanent an opponent controls and all tokens that player controls with the
//! same name as that permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const THAT_PLAYER: Players = controller_of(THAT);
const SAME_NAME_TOKENS: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &THAT_PLAYER,
    filter: Filter::All(&[Filter::Token, Filter::SameNameAs(&THAT)]),
};

pub static CARD: CardDef = Printed::LegionsToAshes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&exile(Objects::And(&THAT, &SAME_NAME_TOKENS)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Legions to Ashes exiles a target creature an opponent controls")
                .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Plains])
                .hand(P0, &[Card::LegionsToAshes])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::LegionsToAshes),
                    Resolve,
                    THEM.controls(Prop::Vanilla, 0),
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ]),
        ];
}
