// Generated from the card store by `just card header`: notes go below the end marker.
//! Klaw, Sonic Subjugator {2}{B}
//! Legendary Creature — Human Rogue Villain, 2/2
//!
//! Sonic Attack — When Klaw enters, target player reveals a number of cards from their hand equal
//! to one plus the number of creature cards in your graveyard. You choose one of them. That player
//! discards that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KlawSonicSubjugator
    .flavor_words(&[FlavorWord::new(0, "Sonic Attack")])
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: target_player(),
                among: hand_of(&target_player()),
                count: Amount::Plus(
                    1,
                    &Amount::Count(&Objects::Matching(&graveyard_of(&you()), creature())),
                ),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            reveal(those()),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            discard_cards(those()),
        ]))])
    .card();
