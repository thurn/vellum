// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostwalk Bastion
//! Snow Land
//!
//! {T}: Add {C}.
//! {1}{S}: Until end of turn, this land becomes a 2/3 Construct artifact creature. It's still a
//! land. ({S} can be paid with one mana from a snow source.)
//! Whenever this land deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostwalkBastion
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{1}{S}"))).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(Objects::TriggeredOn),
            skip_next_untap(Objects::TriggeredOn),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
