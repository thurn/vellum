// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of Iron Man {4}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Tap up to one target creature. It doesn't untap during its controller's untap step for as
//! long as this Saga remains on the battlefield.
//! II — Draw two cards.
//! III — You may put an artifact card with mana value 5 or less from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriginOfIronMan
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
            ])),
        Ability::chapter(2).effect(&draw(you(), 2)),
        Ability::chapter(3).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(5)]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It), (2, Reference::Name)])])
    .card();
