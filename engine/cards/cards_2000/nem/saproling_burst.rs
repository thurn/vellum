// Generated from the card store by `just card header`: notes go below the end marker.
//! Saproling Burst {4}{G}
//! Enchantment
//!
//! Fading 7 (This enchantment enters with seven fade counters on it. At the beginning of your
//! upkeep, remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this enchantment: Create a green Saproling creature token. It has
//! "This token's power and toughness are each equal to the number of fade counters on Saproling
//! Burst."
//! When this enchantment leaves the battlefield, destroy all tokens created with this enchantment.
//! They can't be regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The counters on the Saproling Burst that created the token and on no other.
const FADE: Amount = Amount::Counters(Objects::Creator, CounterKind::Fade);
static SAPROLING: CardDef = Token::SaprolingToken
    .without_power_toughness()
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&FADE, &FADE)],
    })])
    .card();

pub static CARD: CardDef = Printed::SaprolingBurst
    .abilities(&[
        Ability::fading(7),
        Ability::fading_upkeep(),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Fade)]))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::triggered(&Trigger::LEAVES).effect(&destroy_without_regeneration(permanents(
            Filter::All(&[Filter::Token, Filter::CreatedWithThis]),
        ))),
    ])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;


    pub const SCENARIOS: &[Scenario] = &[
        // Dress Down leaves the token no ability and it has no size of its own, so it is 0/0
        // and dies with six fade counters still on Saproling Burst.
        Scenario::new("without its ability the token dies")
            .interaction(&[Card::DressDown])
            .hand(P0, &[Card::SaprolingBurst])
            .battlefield(
                P0,
                &[
                    Card::DressDown,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::SaprolingBurst),
                Resolve,
                ME.activates(Card::SaprolingBurst, 2),
                Resolve,
                ME.controls(Token::SaprolingToken.name, 0),
            ]),
    ];
}
