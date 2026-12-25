// Generated from the card store by `just card header`: notes go below the end marker.
//! Jefferies Tube {1}
//! Artifact
//!
//! {2}, {T}: Put two charge counters on target artifact.
//! {3}, {T}: Target creature you control can't be blocked this turn.
//! {4}, {T}: Draw a card. You may put a land card from your hand onto the battlefield tapped.
// End of the generated card header.
// Provisional (unread 2cf776a43f7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::JefferiesTube
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&add_counters(target(), CounterKind::Charge, 2)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ]),
        ])),
    ])
    .card();
