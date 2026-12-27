// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin Baan {2}{W}{U}
//! Legendary Planeswalker — Dovin, loyalty 3
//!
//! +1: Until your next turn, up to one target creature gets -3/-0 and its activated abilities can't
//! be activated.
//! −1: You gain 2 life and draw a card.
//! −7: You get an emblem with "Your opponents can't untap more than two permanents during their
//! untap steps."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Dovin Baan Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::UntapAtMost {
            permanents: Filter::Any,
            limit: 2,
        },
        when: When::Never,
    })])],
);

pub static CARD: CardDef = Printed::DovinBaan
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(-3, 0)],
                    Duration::UntilYourNextTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::ActivateAbilitiesOf(target()),
                        when: When::Never,
                    },
                    Duration::UntilYourNextTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
            gain_life(you(), 2),
            draw(you(), 1),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[
        Wording::of(0).with_duration_first().joined(&[Join::And]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
