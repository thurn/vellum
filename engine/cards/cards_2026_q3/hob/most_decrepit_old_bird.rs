// Generated from the card store by `just card header`: notes go below the end marker.
//! Most Decrepit Old Bird {U}
//! Creature — Bird, 1/1
//!
//! Flying
//! Threshold — This creature gets +1/+1 as long as there are seven or more cards in your graveyard.
//!
//! Speak Secrets {1}{U}
//! Sorcery — Adventure
//!
//! Mill four cards, then put an instant or sorcery card from among them into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MostDecrepitOldBird,
    PrintedShape::MostDecrepitOldBird,
    &[
        Printed::MostDecrepitOldBird
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Count(&graveyard_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                )),
                modifications: &[Modification::ModifyPt(1, 1)],
            })])
            .flavor_words(&[FlavorWord::new(0, "Threshold")]),
        Printed::SpeakSecrets.abilities(&[Ability::spell().effect(&sequence(&[
            mill(you(), 4),
            choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]))]),
    ],
);
