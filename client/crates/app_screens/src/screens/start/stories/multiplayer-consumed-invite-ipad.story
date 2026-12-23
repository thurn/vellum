story table 1180x820 desktop
safe 0 0 25 0
// Return from the guest's finished match to Multiplayer. The report's fixture ends before
// the menu opens, so this story supplies the room and replays the Join and return to the menu.
message {"kind":"response","command":"list_agents","value":[{"description":{"id":"agent-pimc72-hidden-30m-anchor-description"},"name":"pimc72-hidden-30m-anchor","title":{"id":"pimc72-hidden-30m-anchor-title"}}]}
message {"kind":"event","event":"vellum-client-open","payload":"start"}
message {"kind":"response","command":"join","request":["AQBkZWFkYmVlZmRlYWRiZWVmZGVhZGJlZWZkZWFkYmVlZg",""],"value":{"format":"constructed","invite":"https://playvellum.com/j#AQBkZWFkYmVlZmRlYWRiZWVmZGVhZGJlZWZkZWFkYmVlZg","seats":[{"player":{"host":{"name":"Sam"}},"deck":"legacy-lands","ready":true,"connected":true},{"player":{"guest":{"name":"Player"}},"deck":"legacy-jeskai-control","ready":true,"connected":true}],"you":1,"state":"over"}}
message {"kind":"response","command":"leave_room","value":null}
message {"kind":"event","event":"vellum-client-lobbies","payload":[{"invite":"other-invite","host":"Sam","format":"constructed","open_seats":1,"seats":2}]}
action still
action press button "Multiplayer"
action still
action type field "invite" "AQBkZWFkYmVlZmRlYWRiZWVmZGVhZGJlZWZkZWFkYmVlZg"
action still
action press region "invite entry" > button "Join game"
action still
action press button "close"
action still
action hover text "Open games"
action move 0,0
action still
