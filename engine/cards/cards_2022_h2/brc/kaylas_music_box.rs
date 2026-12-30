// Generated from the card store by `just card header`: notes go below the end marker.
//! Kayla's Music Box {2}
//! Legendary Artifact
//!
//! {W}, {T}: Look at the top card of your library, then exile it face down. (You may look at it any
//! time.)
//! {T}: Until end of turn, you may play cards you own exiled with Kayla's Music Box.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may play cards you own exiled with Kayla's Music Box."
static PLAY_YOURS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlayOwnedExiledWithThis,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::KaylasMusicBox
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&sequence(&[
            look_at(you(), top_of_library(&you(), 1)),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinkedSeenBy {
                    cards: those(),
                    viewer: you(),
                },
            )),
        ])),
        Ability::activated(Cost::TAP).effect(&Effect::ChangeRule {
            rule: &PLAY_YOURS,
            duration: Duration::EndOfTurn,
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
