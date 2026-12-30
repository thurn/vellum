// Generated from the card store by `just card header`: notes go below the end marker.
//! Polygoyf {2}{G}
//! Creature — Lhurgoyf, */1+*
//!
//! Trample, myriad (Whenever this creature attacks, for each opponent other than defending player,
//! you may create a token copy that's tapped and attacking that player or a planeswalker they
//! control. Exile the tokens at end of combat.)
//! Polygoyf's power is equal to the number of card types among cards in all graveyards and its
//! toughness is equal to that number plus 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::Polygoyf
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::myriad(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GOYF: &str = Card::Polygoyf;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("In a duel, myriad makes no token")
        .battlefield(P0, &[GOYF])
        .graveyard(P1, &[Card::LightningBolt, Card::GrizzlyBears])
        .interaction(&[Card::LightningBolt])
        .actions(&[
            ME.attacks_with(GOYF),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GOYF, 1),
            THEM.life(18),
        ])];
}
