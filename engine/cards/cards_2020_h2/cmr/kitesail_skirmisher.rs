// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitesail Skirmisher {3}{U}
//! Creature — Human Pirate, 3/1
//!
//! Flying
//! Whenever this creature attacks, another target creature attacking the same player or
//! planeswalker gains flying until end of turn.
//! Encore {4}{U} ({4}{U}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitesailSkirmisher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::AttackingSameAs(&Objects::This),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::encore(
            mana("{4}{U}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
