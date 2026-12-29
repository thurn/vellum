// Generated from the card store by `just card header`: notes go below the end marker.
//! Elda, Conjurer of Spectacle {2}{G}{W}
//! Legendary Creature — Human Wizard, 2/2
//!
//! The first nonlegendary creature spell you cast each turn has demonstrate. (When you cast that
//! spell, you may copy it. If you do, choose an opponent to also copy it. Each copy becomes a
//! token.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLEGENDARY_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
]);

/// "The first nonlegendary creature spell you cast each turn has demonstrate."
static FIRST_DEMONSTRATE_GRANT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantFirstCastAbility {
        spells: NONLEGENDARY_CREATURE,
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::EldaConjurerOfSpectacle
    .abilities(&[Ability::rule_change(&FIRST_DEMONSTRATE_GRANT)])
    .grants(&[Ability::DEMONSTRATE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELDA: &str = Card::EldaConjurerOfSpectacle;
    const LIONS: &str = Card::SavannahLions;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("first nonlegendary creature spell gets demonstrate")
            .interaction(&[LIONS])
            .battlefield(P0, &[ELDA, Card::Plains])
            .hand(P0, &[LIONS])
            .actions(&[
                ME.casts(LIONS),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(LIONS, 2),
                THEM.controls(LIONS, 1),
            ]),
        Scenario::new("second nonlegendary creature spell in same turn does not get demonstrate")
            .interaction(&[LIONS])
            .battlefield(P0, &[ELDA, Card::Plains, Card::Forest, Card::Forest])
            .hand(P0, &[LIONS, BEARS])
            .actions(&[
                ME.casts(LIONS),
                Resolve,
                ME.no(),
                Resolve,
                ME.casts(BEARS),
                stack(1),
                Resolve,
                ME.controls(LIONS, 1),
                ME.controls(BEARS, 1),
                THEM.controls(LIONS, 0),
                THEM.controls(BEARS, 0),
            ]),
        Scenario::new("legendary creature cast first does not consume the grant")
            .interaction(&[LIONS, Card::IsamaruHoundOfKonda])
            .battlefield(P0, &[ELDA, Card::Plains, Card::Plains])
            .hand(P0, &[Card::IsamaruHoundOfKonda, LIONS])
            .actions(&[
                ME.casts(Card::IsamaruHoundOfKonda),
                stack(1),
                Resolve,
                ME.casts(LIONS),
                Resolve,
                ME.yes(),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(Card::IsamaruHoundOfKonda, 1),
                ME.controls(LIONS, 2),
                THEM.controls(LIONS, 1),
            ]),
    ];
}
