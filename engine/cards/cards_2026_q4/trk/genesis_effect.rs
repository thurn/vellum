// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Effect {4}{R}
//! Instant
//!
//! Genesis Effect deals 6 damage to target creature. Destroy target land you control. Create a
//! tapped Planet land token named New Planet with "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread 89fedd02dcf7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Genesis Effect
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::GenesisEffect
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            destroy(nth_target(1)),
            create_tapped_tokens(you(), &NEW_PLANET, 1),
        ]))])
    .card()
    .creating(&[&NEW_PLANET]);
