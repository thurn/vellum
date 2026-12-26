// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Moonrise {R}{G}
//! Sorcery
//!
//! It becomes night. Until end of turn, target creature gets +1/+0 and gains trample and "Whenever
//! this creature deals combat damage to a player, draw a card."
//! Flashback {2}{R}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 7590050413ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalMoonrise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::ItBecomes(TimeOfDay::Night),
            modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}{G}"),
        parts: &[],
    }])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
