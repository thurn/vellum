// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Unicorn {3}{W}
//! Creature — Unicorn, 3/4
//!
//! Vigilance
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, prevent all
//! combat damage that would be dealt to creatures you control this turn. Other creatures you
//! control gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::LoyalUnicorn
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Commander,
                        Filter::Owned(&Players::You),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .lieutenant()
            .effect(&sequence(&[
                prevent_damage(
                    Recipients::Permanents(CREATURES),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    true,
                ),
                modify(
                    Objects::Other(&CREATURES),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
