// Generated from the card store by `just card header`: notes go below the end marker.
//! Immortus, Master of Eternity {2}{U}{U}
//! Legendary Creature — Human Hero Villain, 2/2
//!
//! {T}: Add {U} for each card you've drawn this turn. Spend this mana only to cast noncreature
//! spells.
//! Power-up — {5}{U}{U}: Each player shuffles their hand and graveyard into their library, then
//! draws seven cards. Put a +1/+1 counter on Immortus. (Activate each power-up ability only once.
//! Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmortusMasterOfEternity
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Blue,
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            )],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Not(&Filter::Types(Types::CREATURE)),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::mana(mana("{5}{U}{U}")))
            .power_up()
            .effect(&sequence(&[
                shuffle_into(
                    each_player(),
                    Objects::CardsIn {
                        players: &each_player(),
                        zones: &[Zone::Hand, Zone::Graveyard],
                    },
                ),
                draw(each_player(), 7),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
