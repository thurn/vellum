// Generated from the card store by `just card header`: notes go below the end marker.
//! Trench Behemoth {5}{U}{U}
//! Creature — Kraken, 7/7
//!
//! Return a land you control to its owner's hand: Untap this creature. It gains hexproof until end
//! of turn.
//! Landfall — Whenever a land you control enters, target creature an opponent controls attacks
//! during its controller's next combat phase if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::TrenchBehemoth
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))]))
        .effect(&sequence(&[
            Effect::Untap(this()),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(target()),
                    when: When::AsUsual,
                },
                Duration::ControllersNextCombat,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
