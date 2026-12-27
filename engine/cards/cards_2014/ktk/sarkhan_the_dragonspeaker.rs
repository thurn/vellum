// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan, the Dragonspeaker {3}{R}{R}
//! Legendary Planeswalker — Sarkhan, loyalty 4
//!
//! +1: Until end of turn, Sarkhan becomes a legendary 4/4 red Dragon creature with flying,
//! indestructible, and haste. (He doesn't lose loyalty while he's not a planeswalker.)
//! −3: Sarkhan deals 4 damage to target creature.
//! −6: You get an emblem with "At the beginning of your draw step, draw two additional cards" and
//! "At the beginning of your end step, discard your hand."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhanTheDragonspeaker
    .abilities(&[
        Ability::loyalty(1).effect(&modify(
            this(),
            &[
                Modification::SetTypes(Types::CREATURE),
                Modification::AddSupertypes(Supertypes::LEGENDARY),
                Modification::SetSubtype(Subtype::Dragon),
                Modification::SetColors(Colors::RED),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::INDESTRUCTIBLE)
                        .union(Keywords::HASTE),
                ),
            ],
            Duration::EndOfTurn,
        )),
        Ability::loyalty(-3)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::loyalty(-6).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Sarkhan, the Dragonspeaker Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
    ])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
