// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of Challenge {2}{G}
//! Sorcery
//!
//! All creatures able to block target creature this turn do so.
//! Ferocious — That creature gains indestructible until end of turn if you control a creature with
//! power 4 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoarOfChallenge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustBlock(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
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
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Ferocious")])
    .card();
