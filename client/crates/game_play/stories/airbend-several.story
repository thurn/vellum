story table 1600x900 desktop

// One effect airbends the viewer's Serra Angel, Portable Hole and Goblin token, the opponent's
// Delver of Secrets and the Counterspell they have on the stack. All five are held in wind and
// lift together. The viewer's two cards land at the right end of the hand fan, the token fades
// out in the air, and the opponent's two land on their exile pile. The spell leaves its place on
// the stack the same way and does not break up as a countered spell does.
card "Plains" #1 battlefield.yours.lands x3
card "Serra Angel" #30 battlefield.yours.creatures stats(4/4)
card "Goblin" #32 battlefield.yours.creatures stats(1/1) token
card "Portable Hole" #31 battlefield.yours.others
card "Island" #10 hand.yours
card "Plains" #11 hand.yours
card "Island" #20 battlefield.theirs.lands x3
card "Delver of Secrets" #40 battlefield.theirs.creatures stats(1/1)
card "Counterspell" #41 stack.theirs

script
{
  "beats": [
    [
      {"act":{"verb":"fly","from":"battlefield","why":"airbent","object":{"attachedTo":null,"combat":null,"controller":"you","counters":[],"damage":0,"exiledBy":null,"exiledWith":null,"facing":"up","keywords":[],"owner":"you","pt":null,"summoningSick":false,"tapped":false,"token":false,"types":[],"zone":"exile","exileCastKind":"airbend","castableFromExile":true,"cost":"{2}","name":"Serra Angel","slot":30}}},
      {"act":{"verb":"fly","from":"battlefield","why":"airbent","object":{"attachedTo":null,"combat":null,"controller":"you","counters":[],"damage":0,"exiledBy":null,"exiledWith":null,"facing":"up","keywords":[],"owner":"you","pt":null,"summoningSick":false,"tapped":false,"token":false,"types":[],"zone":"exile","exileCastKind":"airbend","castableFromExile":true,"cost":"{2}","name":"Portable Hole","slot":31}}},
      {"act":{"verb":"vanish","subject":{"kind":"object","slot":32},"from":"battlefield","why":"airbent","object":null}},
      {"act":{"verb":"fly","from":"battlefield","why":"airbent","object":{"attachedTo":null,"combat":null,"controller":"opponent","counters":[],"damage":0,"exiledBy":null,"exiledWith":null,"facing":"up","keywords":[],"owner":"opponent","pt":null,"summoningSick":false,"tapped":false,"token":false,"types":[],"zone":"exile","exileCastKind":"airbend","name":"Delver of Secrets","slot":40}}},
      {"act":{"verb":"fly","from":"stack","why":"airbent","object":{"attachedTo":null,"combat":null,"controller":"opponent","counters":[],"damage":0,"exiledBy":null,"exiledWith":null,"facing":"up","keywords":[],"owner":"opponent","pt":null,"summoningSick":false,"tapped":false,"token":false,"types":[],"zone":"exile","exileCastKind":"airbend","name":"Counterspell","slot":41}}}
    ]
  ]
}
end-script
