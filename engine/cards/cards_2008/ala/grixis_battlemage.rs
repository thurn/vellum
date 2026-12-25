// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Battlemage {2}{B}
//! Creature — Human Wizard, 2/2
//!
//! {U}, {T}: Draw a card, then discard a card.
//! {R}, {T}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 73d70f017463, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrixisBattlemage
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
