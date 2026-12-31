// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade of Selves {2}
//! Artifact — Equipment
//!
//! Equipped creature has myriad. (Whenever it attacks, for each opponent other than defending
//! player, you may create a token copy that's tapped and attacking that player or a planeswalker
//! they control. Exile the tokens at end of combat.)
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeOfSelves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Blade of Selves on Man-o'-War returns a creature for each token copy that enters",
    )
    .interaction(&[Card::ManOWar])
    .at(1, P0, TurnStep::PrecombatMain)
    .seats(4)
    .life(P0, 40)
    .life(P1, 40)
    .life(P2, 40)
    .life(P3, 40)
    .battlefield(
        P0,
        &[
            Card::BladeOfSelves,
            Card::ManOWar,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .battlefield(
        P1,
        &[
            Card::SilvercoatLion,
            Card::PillarfieldOx,
            Card::GrizzlyBears,
        ],
    )
    .actions(&[
        Action::activate(P0, Card::BladeOfSelves, 1),
        Action::Resolve,
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, Card::ManOWar),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::choose(P0, DecisionKind::TriggerOrder, Card::ManOWar),
        Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
        Action::choose(P0, DecisionKind::Target, Card::PillarfieldOx),
        Action::answer(P1, DecisionKind::Blocker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::ManOWar,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(Card::SilvercoatLion),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(Card::PillarfieldOx),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::GrizzlyBears,
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 38,
        }),
        Action::assert(Assertion::Life {
            player: P2,
            life: 38,
        }),
        Action::assert(Assertion::Life {
            player: P3,
            life: 38,
        }),
    ])];
}
