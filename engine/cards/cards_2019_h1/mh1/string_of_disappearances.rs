// Generated from the card store by `just card header`: notes go below the end marker.
//! String of Disappearances {U}
//! Instant
//!
//! Return target creature to its owner's hand. Then that creature's controller may pay {U}{U}. If
//! the player does, they may copy this spell and may choose a new target for that copy.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StringOfDisappearances
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            may_pay(its_controller(), mana("{U}{U}")),
            if_then(
                if_you_do(),
                &may(
                    its_controller(),
                    &copy_spell_for(its_controller(), Objects::This),
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen, Join::Stop, Join::And])
        .refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Creature)),
            (3, Reference::Name),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::StringOfDisappearances;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The returned creature's controller pays to copy String of Disappearances and changes its target",
    )
    .battlefield(P0, &[Card::Island, Card::Island, Card::Island, Prop::Vanilla])
    .battlefield(P1, &[Card::Island, Card::Island, Prop::GreenCreature])
    .hand(P0, &[SPELL])
    .actions(&[
        ME.casts(SPELL),
        ME.targets(Prop::GreenCreature),
        Resolve,
        THEM.yes(),
        THEM.yes(),
        THEM.targets(Prop::Vanilla),
        Resolve,
        ME.no(),
        THEM.has(Zone::Hand, Prop::GreenCreature, 1),
        ME.has(Zone::Hand, Prop::Vanilla, 1),
        stack(0),
    ])];
}
