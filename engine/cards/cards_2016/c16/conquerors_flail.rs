// Generated from the card store by `just card header`: notes go below the end marker.
//! Conqueror's Flail {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each color among permanents you control.
//! As long as this Equipment is attached to a creature, your opponents can't cast spells during
//! your turn.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORS: Amount = Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You)));

static CANT_CAST: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ConquerorsFlail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(&COLORS, &COLORS, PtSigns::Plus)],
        }),
        Ability::rule_change(&CANT_CAST).only_if(&Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::Is(Objects::AttachedTo, Filter::Types(Types::CREATURE)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLAIL: &str = Card::ConquerorsFlail;
    const WEARER: &str = Prop::Vanilla;

    const BASE: Scenario = Scenario::new("base")
        .interaction(&[Card::LightningBolt])
        .battlefield(P0, &[FLAIL, WEARER, Card::Plains, Card::Plains])
        .battlefield(P1, &[Card::Mountain])
        .hand(P1, &[Card::LightningBolt]);

    pub const SCENARIOS: &[Scenario] = &[
        // The blue creature is the only color, so +1/+1.
        BASE.titled("an attached Flail stops an opponent casting on your turn")
            .actions(&[
                ME.activates(FLAIL, 2),
                Resolve,
                ME.pt(WEARER, 3, 2),
                ME.passes(),
                ME.deciding(DecisionKind::Attacker, 2),
                THEM.has(Zone::Hand, Card::LightningBolt, 1),
            ]),
        BASE.titled("an unattached Flail stops nothing").actions(&[
            ME.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(WEARER),
            ME.has(Zone::Graveyard, WEARER, 1),
        ]),
    ];
}
