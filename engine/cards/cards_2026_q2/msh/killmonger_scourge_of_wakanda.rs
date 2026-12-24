// Generated from the card store by `just card header`: notes go below the end marker.
//! Killmonger, Scourge of Wakanda {2}{B}{G}
//! Legendary Creature — Human Mercenary Villain, 3/3
//!
//! When Killmonger enters, you may sacrifice another creature. When you do, destroy target nonland
//! permanent an opponent controls.
//! As long as there are two or more creature cards in your graveyard, Killmonger gets +2/+1.
// End of the generated card header.
// Provisional (unread 382b3eecd1c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillmongerScourgeOfWakanda
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .card();
