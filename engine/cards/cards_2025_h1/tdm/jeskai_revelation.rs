// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Revelation {4}{U}{R}{W}
//! Instant
//!
//! Return target spell or permanent to its owner's hand. Jeskai Revelation deals 4 damage to any
//! target. Create two 1/1 white Monk creature tokens with prowess. Draw two cards. You gain 4 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::JeskaiRevelation
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any),
            TargetSpec::any_target(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(4),
            },
            create_tokens(you(), &MONK, 2),
            draw(you(), 2),
            gain_life(you(), 4),
        ]))])
    .card()
    .creating(&[&MONK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
