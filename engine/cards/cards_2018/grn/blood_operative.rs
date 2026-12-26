// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Operative {1}{B}{B}
//! Creature — Vampire Assassin, 3/1
//!
//! Lifelink
//! When this creature enters, you may exile target card from a graveyard.
//! Whenever you surveil, if this card is in your graveyard, you may pay 3 life. If you do, return
//! this card to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodOperative
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&may(you(), &exile(target()))),
        Ability::triggered(&Trigger::surveils(Players::You))
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(3)])),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Blood Operative exiled from the graveyard asks for no life")
                .interaction(&[Card::Consider, Card::TormodsCrypt])
                .battlefield(P0, &[Card::Island])
                .battlefield(P1, &[Card::TormodsCrypt])
                .hand(P0, &[Card::Consider])
                .graveyard(P0, &[Card::BloodOperative])
                .library(P0, &[Card::Plains, Card::Swamp])
                .actions(&[
                    ME.casts(Card::Consider),
                    Resolve,
                    ME.done_picking(),
                    THEM.activates(Card::TormodsCrypt, 0),
                    THEM.targets_player(ME),
                    Resolve,
                    ME.life(20),
                    ME.has(Zone::Exile, Card::BloodOperative, 1),
                ]),
        ];
}
