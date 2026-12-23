// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruelclaw's Heist {B}{B}
//! Sorcery
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Target opponent reveals their hand. You choose a nonland card from it. Exile that card. If the
//! gift was promised, you may cast that card for as long as it remains exiled, and mana of any type
//! can be spent to cast it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::CruelclawsHeist
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.any_mana(),
                ),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();
