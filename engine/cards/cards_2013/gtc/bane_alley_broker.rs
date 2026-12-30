// Generated from the card store by `just card header`: notes go below the end marker.
//! Bane Alley Broker {1}{U}{B}
//! Creature — Human Rogue, 0/3
//!
//! {T}: Draw a card, then exile a card from your hand face down.
//! You may look at cards exiled with this creature.
//! {U}{B}, {T}: Return a card exiled with this creature to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaneAlleyBroker
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            draw(you(), 1),
            choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(those()),
            )),
        ])),
        Ability::rule_change(&RuleChange {
            players: you(),
            when: When::AsUsual,
            what: Governed::LookAtExiledWithThis,
        }),
        Ability::activated(Cost::of(mana("{U}{B}"), &[CostPart::TAP])).effect(&sequence(&[
            choose(
                you(),
                exiled_with_this(),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
