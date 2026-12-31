// Generated from the card store by `just card header`: notes go below the end marker.
//! Counterlash {4}{U}{U}
//! Instant
//!
//! Counter target spell. You may cast a spell that shares a card type with it from your hand
//! without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Counterlash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &CastTerms::FREE.spells(&Filter::SharesCardTypeWith(&target())),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The countered spell has left the stack by the time the free cast is offered, and
        // its card type is still the one compared.
        Scenario::new("Counterlash casts a creature free after countering one")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::GreenCreature, Card::Counterlash, Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                ME.casts(Card::Counterlash),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
