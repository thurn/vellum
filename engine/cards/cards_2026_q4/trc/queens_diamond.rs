// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen's Diamond {4}
//! Legendary Artifact — Spacecraft, 5/5
//!
//! {T}: Choose a color. Add one mana of that color for each charge counter on Queen's Diamond.
//! Spend this mana only to cast your commander.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying, vigilance, haste
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COMMANDER_MANA: ManaRestriction = ManaRestriction {
    cast: Filter::YOUR_COMMANDER_CARD,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::QueensDiamond
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Counters(
                this(),
                CounterKind::Charge,
            ))],
        )
        .spent_only(&COMMANDER_MANA),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::HASTE),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).chooses_the_color()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIAMOND: &str = Card::QueensDiamond;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two charge counters pay for the commander from hand")
            .format(GameFormat::Commander)
            .hand(P0, &[Prop::GreenCreature])
            .commander(P0, Prop::GreenCreature)
            .command_zone(P1, &[Prop::Flier])
            .permanents(
                P0,
                &[Permanent::new(DIAMOND).counters(CounterKind::Charge, 2)],
            )
            .actions(&[
                ME.activates(DIAMOND, 0),
                ME.chooses_color(Colors::GREEN),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Eight charge counters make the Spacecraft a 5/5")
            .permanents(
                P0,
                &[Permanent::new(DIAMOND).counters(CounterKind::Charge, 8)],
            )
            .actions(&[ME.creature(DIAMOND, true), ME.pt(DIAMOND, 5, 5)]),
    ];
}
