story table 1728x1117 desktop
// The game capture omitted the open menu. Restore the navigation to the invite field.
capture multiplayer-host-join 400000000 you 2 catch-up
story-catalog []
message {"kind":"response","command":"list_agents","value":[{"description":{"id":"agent-pimc72-hidden-30m-anchor-description"},"name":"pimc72-hidden-30m-anchor","title":{"id":"agent-pimc72-hidden-30m-anchor-title"}}]}
message {"kind":"event","event":"vellum-client-handoff","payload":{"screen":"start","menu":{"route":"multiplayer"}}}
