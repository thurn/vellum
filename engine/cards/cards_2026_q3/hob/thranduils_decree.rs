// Generated from the card store by `just card header`: notes go below the end marker.
//! Thranduil's Decree {4}{U}{U}
//! Instant
//!
//! Counter target spell. If a permanent spell is countered this way, exile it instead of putting it
//! into its owner's graveyard. You may cast that card without paying its mana cost for as long as
//! it remains exiled.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranduilsDecree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            Condition::Is(target(), Filter::Types(Types::PERMANENT)),
            &sequence(&[
                counter_and_exile(target()),
                permit_cast(you(), those(), Duration::Indefinite, CastTerms::FREE),
            ]),
            &counter(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DECREE: &str = Card::ThranduilsDecree;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A countered permanent spell is exiled and may be cast later for free")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::MindStone])
            .battlefield(P0, &[Card::Island; 6])
            .hand(P0, &[DECREE])
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Card::MindStone])
            .actions(&[
                THEM.casts(Card::MindStone),
                ME.casts(DECREE),
                THEM.has(Zone::Exile, Card::MindStone, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::MindStone),
                Resolve,
                ME.controls(Card::MindStone, 1),
            ]),
        Scenario::new("A countered sorcery goes to the graveyard")
            .interaction(&[Card::Divination])
            .battlefield(P0, &[Card::Island; 9])
            .hand(P0, &[Card::Divination, DECREE])
            .actions(&[
                ME.casts(Card::Divination),
                ME.casts(DECREE),
                Resolve,
                ME.has(Zone::Graveyard, Card::Divination, 1),
            ]),
    ];
}
