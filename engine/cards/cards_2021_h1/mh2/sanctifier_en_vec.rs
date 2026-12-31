// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctifier en-Vec {W}{W}
//! Creature — Human Cleric, 2/2
//!
//! Protection from black and from red
//! When this creature enters, exile all cards that are black or red from all graveyards.
//! If a black or red permanent, spell, or card not on the battlefield would be put into a
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Black or red".
static BLACK_OR_RED: Filter = Filter::Colors(Colors::BLACK.union(Colors::RED));

pub static CARD: CardDef = Printed::SanctifierEnVec
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK.union(Colors::RED),
            ))],
        }),
        when_enters(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Colors(Colors::BLACK.union(Colors::RED)),
        })),
        Ability::replacing(&Replacement::put_into(
            &BLACK_OR_RED,
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sanctifier en-Vec exiles black and red cards from graveyards as it enters",
    )
    .interaction(&[Card::Divination, Card::LightningBolt, Card::FatalPush])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Plains, Card::Plains])
    .hand(P0, &[Card::SanctifierEnVec])
    .graveyard(P0, &[Card::Divination, Card::LightningBolt])
    .library(P0, &[Card::Island; 20])
    .graveyard(P1, &[Card::FatalPush])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::SanctifierEnVec),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::SanctifierEnVec,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::Divination),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: Some(Card::FatalPush),
            count: 1,
        }),
    ])];
}
