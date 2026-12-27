// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalitas, Bloodchief of Ghet {5}{B}{B}
//! Legendary Creature — Vampire Warrior, 5/5
//!
//! {B}{B}{B}, {T}: Destroy target creature. If that creature dies this way, create a black Vampire
//! creature token. Its power is equal to that creature's power and its toughness is equal to that
//! creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VAMPIRE: CardDef = Token::VampireToken.card();

pub static CARD: CardDef = Printed::KalitasBloodchiefOfGhet
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                if_then(
                    Condition::Is(those(), Filter::InZone(Zone::Graveyard)),
                    &Effect::Bring(Bring::TokenWithStats {
                        token: &VAMPIRE,
                        from: target(),
                    }),
                ),
            ])),
    ])
    .card()
    .creating(&[&VAMPIRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
