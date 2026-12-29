// Generated from the card store by `just card header`: notes go below the end marker.
//! Killian's Confidence {W}{B}
//! Sorcery
//!
//! Target creature gets +1/+1 until end of turn. Draw a card.
//! Whenever one or more creatures you control deal combat damage to a player, you may pay {W/B}. If
//! you do, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KilliansConfidence
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                draw(you(), 1),
            ])),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[creature(), yours()]),
            Players::EachPlayer,
        ))
        .in_graveyard()
        .effect(&sequence(&[
            may_pay(you(), mana("{W/B}")),
            if_then(if_you_do(), &return_to_hand(this())),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
