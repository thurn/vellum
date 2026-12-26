// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamescroll Celebrant {1}{R}
//! Creature — Human Shaman, 2/1
//!
//! Whenever an opponent activates an ability that isn't a mana ability, this creature deals 1
//! damage to that player.
//! {1}{R}: This creature gets +2/+0 until end of turn.
//!
//! Revel in Silence {W}{W}
//! Instant
//!
//! Your opponents can't cast spells or activate planeswalkers' loyalty abilities this turn.
//! Exile Revel in Silence.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Your opponents can't cast spells ... this turn."
const NO_SPELLS: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

/// "Your opponents can't ... activate planeswalkers' loyalty abilities this turn."
const NO_LOYALTY: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::ActivateLoyaltyAbilities(permanents(Filter::Types(Types::PLANESWALKER))),
    when: When::Never,
};

pub static CARD: CardDef = card_with_shape(
    Card::FlamescrollCelebrant,
    PrintedShape::FlamescrollCelebrant,
    &[
        Printed::FlamescrollCelebrant.abilities(&[
            Ability::triggered(&Trigger::activates(Players::EachOpponent))
                .effect(&deal_damage_to(Players::ThatPlayer, 1)),
            Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        ]),
        Printed::RevelInSilence.abilities(&[Ability::spell().effect(&sequence(&[
            change_rule(&NO_SPELLS, Duration::EndOfTurn),
            change_rule(&NO_LOYALTY, Duration::EndOfTurn),
            exile(this()),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CELEBRANT: &str = Card::FlamescrollCelebrant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Revel in Silence stops an opponent's planeswalker but not their Equipment")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[CELEBRANT])
            .battlefield(
                P1,
                &[
                    Prop::Planeswalker,
                    Prop::Equipment,
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                THEM.can_activate(Prop::Planeswalker, true),
                THEM.activates(Prop::Equipment, 1),
                ME.casts_face(CELEBRANT, FaceIx::BACK),
                Resolve,
                ME.has(Zone::Exile, CELEBRANT, 1),
                THEM.can_activate(Prop::Planeswalker, false),
                THEM.can_activate(Prop::Equipment, true),
            ]),
        Scenario::new("Revel in Silence leaves its caster's planeswalker alone")
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Planeswalker])
            .hand(P0, &[CELEBRANT])
            .actions(&[
                ME.casts_face(CELEBRANT, FaceIx::BACK),
                Resolve,
                ME.can_activate(Prop::Planeswalker, true),
            ]),
    ];
}
