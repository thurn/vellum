// Generated from the card store by `just card header`: notes go below the end marker.
//! Onakke Oathkeeper {1}{W}
//! Creature — Ogre Spirit, 0/4
//!
//! Creatures can't attack planeswalkers you control unless their controller pays {1} for each
//! creature they control that's attacking a planeswalker you control.
//! {4}{W}{W}, Exile this card from your graveyard: Return target planeswalker card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAX: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::WalkerAttackTax(1),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::OnakkeOathkeeper
    .abilities(&[
        Ability::rule_change(&TAX),
        Ability::activated(Cost::of(
            mana("{4}{W}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .card();
