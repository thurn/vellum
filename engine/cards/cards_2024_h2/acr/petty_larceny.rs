// Generated from the card store by `just card header`: notes go below the end marker.
//! Petty Larceny {3}{B}
//! Sorcery
//!
//! Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Look at the top two cards of target opponent's library and exile those cards face down. You may
//! play those cards for as long as they remain exiled, and mana of any type can be spent to cast
//! them. Create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PettyLarceny
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&target_player(), 2),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{B}"),
    )])
    .card()
    .creating(&[&TREASURE]);
