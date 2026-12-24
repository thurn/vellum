// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Charm {1}{W}
//! Instant
//!
//! Choose one —
//! • Thraben Charm deals damage equal to twice the number of creatures you control to target
//! creature.
//! • Destroy target enchantment.
//! • Exile any number of target players' graveyards.
// End of the generated card header.

use crate::prelude::*;

/// "Twice the number of creatures you control".
const TWICE_YOUR_CREATURES: Amount = Amount::Sum(&YOUR_CREATURES, &YOUR_CREATURES);
const YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::ThrabenCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: TWICE_YOUR_CREATURES,
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        ),
        Mode::new(
            &exile(cards_in(
                Zone::Graveyard,
                &nth_target_player(0),
                Filter::Any,
            )),
            // A game seats at most six players, and a mode's targets are a fixed number.
            &[TargetSpec::up_to(6, TargetKind::Player, Filter::Any)],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARM: &str = Card::ThrabenCharm;
    const PLAINS: &[&str] = &[Card::Plains, Card::Plains, Prop::Vanilla, Prop::Vanilla];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thraben Charm deals twice as much damage as you control creatures")
            .battlefield(P0, PLAINS)
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[CHARM])
            .actions(&[
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Thraben Charm destroys an enchantment")
            .interaction(&[Card::GloriousAnthem])
            .battlefield(P0, PLAINS)
            .battlefield(P1, &[Card::GloriousAnthem])
            .hand(P0, &[CHARM])
            .actions(&[
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(Card::GloriousAnthem),
                Resolve,
                THEM.has(Zone::Graveyard, Card::GloriousAnthem, 1),
            ]),
        Scenario::new("Thraben Charm exiles two players' graveyards")
            .battlefield(P0, PLAINS)
            .graveyard(P0, &[Prop::Vanilla])
            .graveyard(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[CHARM])
            .actions(&[
                ME.casts(CHARM),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.target_count(2),
                ME.targets_player(ME),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
    ];
}
