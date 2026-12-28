// Generated from the card store by `just card header`: notes go below the end marker.
//! Erratic Explosion {2}{R}
//! Sorcery
//!
//! Choose any target. Reveal cards from the top of your library until you reveal a nonland card.
//! Erratic Explosion deals damage equal to that card's mana value to that permanent or player. Put
//! the revealed cards on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That card".
const NONLAND: Objects = matching(&Objects::Those, nonland());

pub static CARD: CardDef = Printed::ErraticExplosion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            reveal_until(you(), nonland()),
            // The revealed cards are moved first, while "those" still names them: after the
            // damage it names what was damaged.
            put_into_library(those(), LibraryPosition::BottomAnyOrder),
            Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                // With no nonland card the set is empty, whose mana value is 0.
                amount: Amount::ManaValue(NONLAND),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Erratic Explosion deals the first nonland card's mana value")
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::ErraticExplosion])
                .library(P0, &[Prop::Vanilla, Card::Island])
                .actions(&[
                    ME.casts(Card::ErraticExplosion),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Library, Prop::Vanilla, 1),
                ]),
        ];
}
