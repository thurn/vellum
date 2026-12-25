// Generated from the card store by `just card header`: notes go below the end marker.
//! Unconventional Tactics {2}{W}
//! Sorcery
//!
//! Target creature gets +3/+3 and gains flying until end of turn.
//! Whenever a Zombie you control enters, you may pay {W}. If you do, return this card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 0a1871acb1b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UnconventionalTactics
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{W}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
