// Generated from the card store by `just card header`: notes go below the end marker.
//! The Promise of Kahless {4}{B}
//! Sorcery
//!
//! You may sacrifice a Klingon or Warrior. If you do, return all other Klingon and Warrior creature
//! cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KLINGON_OR_WARRIOR: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Klingon),
    Filter::Subtype(Subtype::Warrior),
]);
pub static CARD: CardDef = Printed::ThePromiseOfKahless
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &sacrifice_chosen(you(), KLINGON_OR_WARRIOR, 1)),
        if_then(
            if_you_do(),
            &put_onto_battlefield(&onto_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    KLINGON_OR_WARRIOR,
                    Filter::Not(&Filter::OneOf(&Objects::Those)),
                ]),
            ))),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("The Promise of Kahless returns every other Klingon, but not the one sacrificed")
        .hand(P0, &[Card::ThePromiseOfKahless])
        .battlefield(P0, &[
            Card::VoqTorchbearer,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ])
        .graveyard(P0, &[Card::VoqTorchbearer, Prop::Vanilla])
        .interaction(&[Card::VoqTorchbearer])
        .actions(&[
            ME.casts(Card::ThePromiseOfKahless),
            Resolve,
            ME.yes(),
            ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
            ME.controls(Card::VoqTorchbearer, 1),
            ME.has(Zone::Graveyard, Card::VoqTorchbearer, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ])];
}
