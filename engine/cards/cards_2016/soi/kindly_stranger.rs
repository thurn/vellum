// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindly Stranger {2}{B}
//! Creature — Human, 2/3
//!
//! Delirium — {2}{B}: Transform this creature. Activate only if there are four or more card types
//! among cards in your graveyard.
//!
//! Demon-Possessed Witch
//! Creature — Human Shaman, 4/3
//!
//! When this creature transforms into Demon-Possessed Witch, you may destroy target creature.
// End of the generated card header.
// Provisional (unread cc9c048839d2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KindlyStranger,
    PrintedShape::KindlyStranger,
    &[
        Printed::KindlyStranger
            .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
                .only_if(&Condition::Compare(
                    Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ))
                .effect(&transform(this()))])
            .flavor_words(&[FlavorWord::new(0, "Delirium")]),
        Printed::DemonPossessedWitch
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .target(&TargetSpec::creature())
            .effect(&may(you(), &destroy(target())))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])]),
    ],
);
