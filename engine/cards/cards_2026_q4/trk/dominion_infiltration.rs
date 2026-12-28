// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominion Infiltration {X}{R}{R}{R}
//! Sorcery
//!
//! Choose X target creatures your opponents control. For each of them, create a token that's a copy
//! of that creature, except it has changeling. Those tokens gain haste. Exile those tokens at the
//! beginning of the next end step. (They're every creature type.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominionInfiltration
    .excepts(&[CopyException(&[CopyChange::AddKeywords(
        Keywords::CHANGELING,
    )])])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&sequence(&[
                for_each_object(
                    target(),
                    &create_copy_except(you(), Objects::Each, ExceptIx::new(0)),
                ),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOMINION: &str = Card::DominionInfiltration;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The copies of two creatures are exiled at the next end step")
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[BEAR, BEAR])
                .hand(P0, &[DOMINION])
                .actions(&[
                    ME.casts(DOMINION),
                    ME.x(2),
                    Resolve,
                    ME.controls(BEAR, 2),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(BEAR, 0),
                    THEM.controls(BEAR, 2),
                ]),
        ];
}
