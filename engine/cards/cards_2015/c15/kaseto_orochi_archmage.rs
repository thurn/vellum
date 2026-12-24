// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaseto, Orochi Archmage {1}{G}{U}
//! Legendary Creature — Snake Wizard, 2/2
//!
//! {G}{U}: Target creature can't be blocked this turn. If that creature is a Snake, it gets +2/+2
//! until end of turn.
// End of the generated card header.
// Provisional (unread 3fa5d6e39224, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KasetoOrochiArchmage
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{U}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Snake),
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
