// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakashima of a Thousand Faces {3}{U}
//! Legendary Creature — Human Rogue, 3/1
//!
//! You may have Sakashima enter as a copy of another creature you control, except it has
//! Sakashima's other abilities.
//! The "legend rule" doesn't apply to permanents you control.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGEND_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LegendRule(permanents(Filter::Whose(&Players::You))),
    when: When::Never,
};

pub static CARD: CardDef = Printed::SakashimaOfAThousandFaces
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &creature_you_control(),
            Some(ExceptIx::new(0)),
        )),
        Ability::rule_change(&LEGEND_RULE),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .grants(&[
        Ability::rule_change(&LEGEND_RULE),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .excepts(&[CopyException(&[
        CopyChange::Has(GrantIx::new(0)),
        CopyChange::Has(GrantIx::new(1)),
    ])])
    .wordings(&[Wording::of(0).short_name()])
    .card();
