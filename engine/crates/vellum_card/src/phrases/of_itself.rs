//! The rule changes a permanent's static ability makes about itself, or about what it is attached
//! to, that have no number to say: "This token can't be sacrificed."

use crate::{Filter, Governed, Objects, Players, RuleChange, When, Zone};

/// "You may choose not to untap this artifact during your untap step.": the rule change of
/// Amber Prison, Rubinia Soulsinger, Rust Tick and Old Man of the Sea, a static ability of
/// the permanent itself ([`When::Optionally`]).
pub const MAY_STAY_TAPPED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(Objects::This),
    when: When::Optionally,
};

/// "Damage isn't removed from this creature during cleanup steps.": the rule change of Ancient
/// Adamantoise ([`Governed::RemoveDamageInCleanup`]), a static ability of the permanent itself.
pub const KEEPS_DAMAGE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::RemoveDamageInCleanup(Objects::This),
    when: When::Never,
};

/// "This token can't be sacrificed.": the rule change Zurgo, Thunder's Decree gives tokens
/// ([`Governed::BeSacrificed`]), a static ability of the permanent itself. As the rule change of a
/// resolving effect ([`crate::phrases::change_rule`]), "It can't be sacrificed this turn.", which
/// stops every player who controls the permanent. Slicer, Hired Muscle.
pub const CANT_BE_SACRIFICED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeSacrificed(Objects::This),
    when: When::Never,
};

/// "Equipped creature ... can't be sacrificed." ([`Governed::BeSacrificed`]): Assault Suit's, a static
/// ability of the Equipment, whoever controls the creature.
pub const ATTACHED_CANT_BE_SACRIFICED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeSacrificed(Objects::AttachedTo),
    when: When::Never,
};

/// "You can't sacrifice [permanents].": a ban on sacrificing the permanents on the battlefield that
/// `yours` accepts ([`Governed::BeSacrificed`]), which must say that you control them
/// (`Filter::Whose(&Players::You)`), because only its controller sacrifices a permanent. A static
/// ability of any permanent. Quark, Humble Proprietor.
pub const fn you_cant_sacrifice(yours: Filter) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::BeSacrificed(Objects::All {
            zone: Zone::Battlefield,
            filter: yours,
        }),
        when: When::Never,
    }
}

/// "Enchanted creature ... can't become suspected." ([`Governed::BecomeSuspected`]): Airtight
/// Alibi's, a static ability of the Aura.
pub const ATTACHED_CANT_BECOME_SUSPECTED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BecomeSuspected(Objects::AttachedTo),
    when: When::Never,
};

/// "Enchanted permanent can't ... crew Vehicles." ([`Governed::Crew`]): Intercessor's Arrest's, a
/// static ability of the Aura.
pub const ATTACHED_CANT_CREW: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Crew(Objects::AttachedTo),
    when: When::Never,
};

/// "Enchanted creature can't ... transform." ([`Governed::Transform`]): Bound by Moonsilver's, a
/// static ability of the Aura. No instruction and no daybound or nightbound ability turns the
/// creature over ([CR 101.2]): "When a rule or effect allows or directs something to happen, and
/// another effect states that it can't happen, the "can't" effect takes precedence." A permanent
/// may still enter the battlefield transformed.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
pub const ATTACHED_CANT_TRANSFORM: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Transform(Objects::AttachedTo),
    when: When::Never,
};

/// "As long as enchanted creature is face down, it can't be turned face up."
/// ([`Governed::TurnFaceUp`]): Unable to Scream's.
pub const ATTACHED_CANT_BE_TURNED_FACE_UP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TurnFaceUp(Objects::AttachedTo),
    when: When::Never,
};

/// "[This] can't be attacked.": the rule change of The Aetherspark ([`Governed::BeAttacked`]), a
/// static ability of the planeswalker itself.
pub const CANT_BE_ATTACKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeAttacked(Objects::This),
    when: When::Never,
};
