// Generated from the card store by `just card header`: notes go below the end marker.
//! Nazahn, Revered Bladesmith {4}{G}{W}
//! Legendary Creature — Cat Artificer, 5/4
//!
//! When Nazahn enters, search your library for an Equipment card and reveal it. If you reveal a
//! card named Hammer of Nazahn this way, put it onto the battlefield. Otherwise, put that card into
//! your hand. Then shuffle.
//! Whenever an equipped creature you control attacks, you may tap target creature defending player
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Equipped,
    ])),
);

pub static CARD: CardDef = Printed::NazahnReveredBladesmith
    .abilities(&[
        when_enters(&sequence(&[
            search(
                you(),
                Filter::Subtype(Subtype::Equipment),
                Found::KeepWithoutShuffle,
            ),
            reveal(those()),
            if_else(
                Condition::Is(those(), Filter::Named("Hammer of Nazahn")),
                &put_onto_battlefield(&onto_battlefield(those())),
                &return_to_hand(those()),
            ),
            shuffle(you()),
        ])),
        Ability::triggered(&EQUIPPED_ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&may(you(), &Effect::Tap(target()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
