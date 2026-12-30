// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Facetaker {2}{U}
//! Creature — Octopus Rogue, 1/4
//!
//! This creature can't be blocked.
//! At the beginning of combat on your turn, you may have this creature become a copy of another
//! target creature until end of turn, except it's 1/4 and has "This creature can't be blocked."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(Objects::This),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CephalidFacetaker
    .abilities(&[
        Ability::rule_change(&UNBLOCKABLE),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&may(
                you(),
                &Effect::BecomeCopy {
                    objects: this(),
                    of: target(),
                    except: Some(ExceptIx::new(0)),
                    duration: Duration::EndOfTurn,
                },
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 4),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::rule_change(&UNBLOCKABLE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FACETAKER: &str = Card::CephalidFacetaker;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // The copy takes the Giant's name and abilities, and keeps 1/4.
        Scenario::new("the Facetaker becomes a 1/4 Hill Giant until end of turn")
            .interaction(&[GIANT])
            .battlefield(P0, &[FACETAKER])
            .battlefield(P1, &[GIANT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.yes(),
                ME.pt(GIANT, 1, 4),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(FACETAKER, 1, 4),
            ]),
    ];
}
