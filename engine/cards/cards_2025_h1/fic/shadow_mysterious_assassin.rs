// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow, Mysterious Assassin {2}{B}
//! Legendary Creature — Human Assassin, 3/3
//!
//! Deathtouch
//! Throw — Whenever Shadow deals combat damage to a player, you may sacrifice another nonland
//! permanent. If you do, draw two cards and each opponent loses life equal to the mana value of the
//! sacrificed permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowMysteriousAssassin
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .recipient_first()
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_another(you(), Filter::Not(&Filter::Types(Types::LAND))),
                ),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        draw(you(), 2),
                        Effect::LoseLife {
                            player: each_opponent(),
                            amount: Amount::ManaValue(Objects::Sacrificed),
                        },
                    ]),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Throw")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
