// Generated from the card store by `just card header`: notes go below the end marker.
//! Expert-Level Safe {2}
//! Artifact
//!
//! When this artifact enters, exile the top two cards of your library face down.
//! {1}, {T}: You and target opponent each secretly choose 1, 2, or 3. Then those choices are
//! revealed. If they match, sacrifice this artifact and put all cards exiled with it into their
//! owners' hands. Otherwise, exile the top card of your library face down.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpertLevelSafe
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library(&you(), 2)),
        ))),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::secret_numbers(you_and_target_player(), 3),
                if_else(
                    Condition::Did,
                    &sequence(&[sacrifice(this()), return_to_hand(exiled_with_this())]),
                    &Effect::Keyword(&KeywordEffect::FaceDown(
                        FaceDownEffect::ExileFaceDownLinked(top_of_library(&you(), 1)),
                    )),
                ),
            ])),
    ])
    .card();
