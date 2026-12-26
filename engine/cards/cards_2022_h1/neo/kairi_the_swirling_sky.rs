// Generated from the card store by `just card header`: notes go below the end marker.
//! Kairi, the Swirling Sky {4}{U}{U}
//! Legendary Creature — Dragon Spirit, 6/6
//!
//! Flying, ward {3}
//! When Kairi dies, choose one —
//! • Return any number of target nonland permanents with total mana value 6 or less to their
//! owners' hands.
//! • Mill six cards, then return up to two instant and/or sorcery cards from your graveyard to your
//! hand.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::KairiTheSwirlingSky
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .total_at_most(Stat::ManaValue, &Amount::Fixed(6))],
            ),
            Mode::new(
                &sequence(&[
                    mill(you(), 6),
                    sequence(&[
                        Effect::ChooseCards {
                            player: you(),
                            among: cards_in(
                                Zone::Graveyard,
                                &you(),
                                Filter::AnyOf(&[
                                    Filter::Types(Types::INSTANT),
                                    Filter::Types(Types::SORCERY),
                                ]),
                            ),
                            count: Amount::Fixed(2),
                            limit: PickLimit::UpTo,
                            prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                        },
                        return_to_hand(those()),
                    ]),
                ]),
                &[],
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
