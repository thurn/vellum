// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrified Hamlet
//! Land
//!
//! When this land enters, choose a land card name.
//! Activated abilities of sources with the chosen name can't be activated unless they're mana
//! abilities.
//! Lands with the chosen name have "{T}: Add {C}."
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND: Filter = land();

/// Nothing is stopped or granted until the trigger has chosen a name. The chosen name stops loyalty abilities ([CR 606.4]) and abilities activated from the hand, a
/// graveyard or exile. The land has its own colorless ability whatever name it chose.
///
/// [CR 606.4]: https://yawgatog.com/resources/magic-rules/#R6064
pub static CARD: CardDef = Printed::PetrifiedHamlet
    .abilities(&[
        when_enters(&sequence(&[
            choose_name_among(you(), &LAND),
            Effect::LinkChosen,
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities: false,
            },
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Chosen(ChosenKind::CardName),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAMLET: &str = Card::PetrifiedHamlet;
    const YAROK: &str = Card::YarokTheDesecrated;
    const FOREST: &str = Card::Forest;
    const WASTELAND: &str = Card::Wasteland;
    const ENDBRINGER: &str = Card::Endbringer;
    const ISLAND: &str = Card::Island;
    const STRIP: &str = Card::StripMine;
    const SANDBAR: &str = Card::LonelySandbar;
    const MOTHER: &str = Card::MotherOfRunes;
    const CONTORTION: &str = Card::SpatialContortion;

    /// P0 plays the Hamlet. Both libraries hold Islands for the turns after this one.
    const fn hamlet(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[HAMLET])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
    }

    pub const SCENARIOS: &[Scenario] = &[
        hamlet("the named land can't be activated except for mana")
            .interaction(&[STRIP])
            .battlefield(P1, &[STRIP])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(STRIP),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(STRIP, false),
            ]),
        hamlet("another name leaves a land's abilities usable")
            .interaction(&[STRIP])
            .battlefield(P1, &[STRIP])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(ISLAND),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.activates(STRIP, 1),
                THEM.targets(HAMLET),
                Resolve,
                ME.controls(HAMLET, 0),
                THEM.controls(STRIP, 0),
            ]),
        // Sources outside the battlefield are stopped too: Lonely Sandbar's cycling.
        hamlet("the named land can't be cycled from a hand")
            .interaction(&[SANDBAR])
            .hand(P1, &[SANDBAR])
            .battlefield(P1, &[ISLAND])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(SANDBAR),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(SANDBAR, false),
            ]),
        // The Hamlet and three Islands pay for two Spatial Contortions at {1}{C} each. The
        // Hamlet makes one {C}, so a named Island has to make the other.
        hamlet("the named land gains a colorless mana ability")
            .interaction(&[CONTORTION])
            .hand(P0, &[HAMLET, CONTORTION, CONTORTION])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(ISLAND),
                ME.casts(CONTORTION),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(CONTORTION),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 0),
            ]),
        // Yarok has the enter trigger resolve twice, and both names apply (see CR 607.2d).
        // Endbringer's {C}{C} can come only from P1's two named lands.
        hamlet("a doubled enter trigger grants both named lands the colorless ability")
            .interaction(&[YAROK, ENDBRINGER])
            .battlefield(P0, &[YAROK])
            .battlefield(P1, &[ENDBRINGER, ISLAND, FOREST])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(ISLAND),
                Resolve,
                ME.names(FOREST),
                THEM.activates(ENDBRINGER, 3),
            ]),
        hamlet("a doubled enter trigger stops both named lands")
            .interaction(&[YAROK, STRIP, WASTELAND])
            .battlefield(P0, &[YAROK])
            .battlefield(P1, &[STRIP, WASTELAND, ISLAND])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(STRIP),
                Resolve,
                ME.names(WASTELAND),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(STRIP, false),
                THEM.can_activate(WASTELAND, false),
            ]),
        // A second Hamlet naming Island leaves the first name in force. Mother of Runes keeps
        // P1's priority a decision.
        hamlet("two Hamlets name two lands")
            .interaction(&[STRIP, MOTHER])
            .hand(P1, &[HAMLET])
            .battlefield(P1, &[STRIP, ISLAND, MOTHER])
            .actions(&[
                ME.plays(HAMLET),
                Resolve,
                ME.names(STRIP),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(HAMLET),
                Resolve,
                THEM.names(ISLAND),
                THEM.can_activate(STRIP, false),
            ]),
    ];
}
