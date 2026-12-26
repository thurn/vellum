// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixalan's Binding {3}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
//! Your opponents can't cast spells with the same name as the exiled card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IxalansBinding
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::ExiledWithThis),
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BINDING: &str = Card::IxalansBinding;
    const BEARS: &str = Card::GrizzlyBears;

    const OWN: Action = Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: BEARS,
        available: true,
    });
    const THEIRS: Action = Action::assert(Assertion::CastAvailable {
        player: P1,
        zone: Zone::Hand,
        card: BEARS,
        available: false,
    });

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Ixalan's Binding stops opponents and not its controller casting the name",
    )
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Forest,
            Card::Forest,
        ],
    )
    .hand(P0, &[BINDING, BEARS])
    .battlefield(P1, &[BEARS, Card::Forest, Card::Forest])
    .hand(P1, &[BEARS, Card::Forest])
    .actions(&[
        ME.casts(BINDING),
        Resolve,
        Resolve,
        THEM.has(Zone::Exile, BEARS, 1),
        OWN,
        advance_to(2, TurnStep::PrecombatMain),
        THEIRS,
    ])];
}
