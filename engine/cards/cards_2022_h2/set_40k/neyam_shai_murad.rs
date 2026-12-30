// Generated from the card store by `just card header`: notes go below the end marker.
//! Neyam Shai Murad {2}{W}{B}
//! Legendary Creature — Human Rogue, 3/3
//!
//! Rogue Trader — Whenever Neyam Shai Murad deals combat damage to a player, you may have that
//! player return target permanent card from their graveyard to their hand. If you do, that player
//! chooses a permanent card in your graveyard, then you put it onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A permanent card in your graveyard".
const YOUR_PERMANENT_CARDS: Objects = Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::You,
    filter: Filter::Types(Types::PERMANENT),
};

pub static CARD: CardDef = Printed::NeyamShaiMurad
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::PERMANENT))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                may(you(), &return_to_hand(target())),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        choose(
                            Players::ThatPlayer,
                            YOUR_PERMANENT_CARDS,
                            Prompt::new(Purpose::Choose)
                                .places(Place::Battlefield, Place::None)
                                .most(1),
                        ),
                        put_onto_battlefield(&onto_battlefield_under(those(), you())),
                    ]),
                ),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Rogue Trader")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEYAM: &str = Card::NeyamShaiMurad;

    const TABLE: Scenario = Scenario::setup().battlefield(P0, &[NEYAM]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("the damaged player picks what Neyam Shai Murad takes from your graveyard")
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .graveyard(P1, &[Card::Ornithopter])
            .actions(&[
                ME.attacks_with(NEYAM),
                ME.yes(),
                THEM.picks(Prop::Flier),
                THEM.has(Zone::Hand, Card::Ornithopter, 1),
                ME.controls(Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        TABLE
            .titled("Neyam Shai Murad takes nothing from a graveyard with no permanent card")
            .graveyard(P0, &[Prop::Sorcery])
            .graveyard(P1, &[Card::Ornithopter])
            .actions(&[
                ME.attacks_with(NEYAM),
                ME.yes(),
                THEM.has(Zone::Hand, Card::Ornithopter, 1),
                ME.controls(Card::Ornithopter, 0),
                ME.has(Zone::Graveyard, Prop::Sorcery, 1),
            ]),
        TABLE
            .titled("with three players the one Neyam Shai Murad damaged chooses")
            .seats(3)
            .graveyard(P0, &[Prop::Vanilla, Prop::Flier])
            .graveyard(P2, &[Card::Ornithopter])
            .actions(&[
                ME.attacks_with(NEYAM),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                ME.yes(),
                Player(P2).picks(Prop::Vanilla),
                Player(P2).has(Zone::Hand, Card::Ornithopter, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
