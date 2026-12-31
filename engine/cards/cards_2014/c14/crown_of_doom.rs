// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Doom {3}
//! Artifact
//!
//! Whenever a creature attacks you or a planeswalker you control, it gets +2/+0 until end of turn.
//! {2}: Target player other than this artifact's owner gains control of it. Activate only during
//! your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target player other than this artifact's owner."
const NOT_THE_OWNER: TargetSpec = TargetSpec::one(
    TargetKind::Player,
    Filter::Whose(&Players::EachOther(&Players::OwnerOf(Objects::This))),
);

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::CrownOfDoom
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}")))
            .during_your_turn()
            .target(&NOT_THE_OWNER)
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
