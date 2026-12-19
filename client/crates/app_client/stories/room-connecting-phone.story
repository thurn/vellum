story feature 393x852 phone
safe 59 0 34 0
// A room just opened, before its connection has: the invite button reads Connecting… and is
// disabled until the host's endpoint has reached a relay and the room has an invite.
feature start
replay
placeholder-faces

message {"kind":"response","command":"list_agents","value":[{"description":{"id":"agent-pimc72-hidden-30m-anchor-description"},"name":"pimc72-hidden-30m-anchor","title":{"id":"agent-pimc72-hidden-30m-anchor-title"}}]}
message {"kind":"event","event":"vellum-client-open","payload":"start"}
message {"kind":"event","event":"vellum-client-room","payload":{"format":"constructed","invite":"","seats":[{"player":{"host":{"name":"Ada"}},"deck":"dimir-hogaak","ready":true,"connected":true},{"player":"open","deck":null,"ready":false,"connected":false}],"you":0,"state":"gathering"}}
view {"session":1,"view":{"battlefield":[],"events":[],"players":{"opponent":{"emblems":[],"graveyard":[],"landsPlayed":0,"library":[],"life":20,"mana":{"black":0,"blue":0,"colorless":0,"green":0,"red":0,"white":0},"mulligan":"kept","mulligans":0},"you":{"emblems":[],"graveyard":[],"landsPlayed":0,"library":[],"life":20,"mana":{"black":0,"blue":0,"colorless":0,"green":0,"red":0,"white":0},"mulligan":"kept","mulligans":0}},"script":{"beats":[],"reset":{"abilities":[]},"timing":[]},"stack":[],"status":{"kind":"idle"},"stops":{"fullControl":false,"theirs":[],"yours":[]},"turn":{"active":"you","flipWinner":null,"number":0,"ownNumber":0,"priority":null,"starting":null,"step":"untap"},"undone":false}}
