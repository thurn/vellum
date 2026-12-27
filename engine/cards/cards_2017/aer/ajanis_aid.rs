// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Aid {2}{G}{W}
//! Enchantment
//!
//! When this enchantment enters, you may search your library and/or graveyard for a card named
//! Ajani, Valiant Protector, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
//! Sacrifice this enchantment: Prevent all combat damage a creature of your choice would deal this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisAid
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Ajani, Valiant Protector"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        )),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)])).effect(
            &sequence(&[
                choose(
                    you(),
                    permanents(creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                prevent_all_combat_damage(those(), PreventSide::By),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::And, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("With no creature the Aid still resolves")
        .battlefield(P0, &[Card::AjanisAid])
        .actions(&[
            ME.activates(Card::AjanisAid, 1),
            Resolve,
            ME.has(Zone::Graveyard, Card::AjanisAid, 1),
        ])];
}
