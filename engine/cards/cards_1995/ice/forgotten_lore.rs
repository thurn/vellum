// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Lore {G}
//! Sorcery
//!
//! Target opponent chooses a card in your graveyard. You may pay {G}. If you do, repeat this
//! process except that opponent can't choose a card already chosen for Forgotten Lore. Then put the
//! last chosen card into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenLore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseUntilUnpaid {
                chooser: target_player(),
                among: cards_in(Zone::Graveyard, &you(), Filter::Any),
                cost: mana("{G}"),
            }),
            return_to_hand(those()),
        ]))])
    .card();
