// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrage of Boulders {2}{R}
//! Sorcery
//!
//! Barrage of Boulders deals 1 damage to each creature you don't control.
//! Ferocious — If you control a creature with power 4 or greater, creatures can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrageOfBoulders
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Not(&yours()),
            ]))),
            amount: Amount::Fixed(1),
        },
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(creature())),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Ferocious")])
    .card();
