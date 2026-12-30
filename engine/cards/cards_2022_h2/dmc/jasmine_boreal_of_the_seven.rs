// Generated from the card store by `just card header`: notes go below the end marker.
//! Jasmine Boreal of the Seven {1}{G}{W}
//! Legendary Creature — Human Druid, 2/4
//!
//! {T}: Add {G}{W}. Spend this mana only to cast creature spells with no abilities.
//! Creatures you control with no abilities can't be blocked by creatures with abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BARE_CREATURE_SPELLS: Filter = Filter::All(&[creature(), Filter::NoAbilities]);

static BARE_CREATURES_ONLY: ManaRestriction = ManaRestriction {
    cast: BARE_CREATURE_SPELLS,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::JasmineBorealOfTheSeven
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::one(ManaColor::Green), Term::one(ManaColor::White)],
        )
        .spent_only(&BARE_CREATURES_ONLY),
        Ability::rule_change(&blocked_by(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::NoAbilities,
            ])),
            BlockedBy::OnlyMatching(&Filter::NoAbilities),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JASMINE: &str = Card::JasmineBorealOfTheSeven;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jasmine's mana casts a creature spell with no abilities")
            .battlefield(P0, &[JASMINE])
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                ME.controls(BEAR, 1),
                ME.tapped(JASMINE, 1),
            ]),
        Scenario::new("a creature with abilities cannot block a creature with none")
            .battlefield(P0, &[JASMINE, BEAR])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        Scenario::new("a creature with no abilities can block a creature with none")
            .battlefield(P0, &[JASMINE, BEAR])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
    ];
}
