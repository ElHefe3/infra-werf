# D070 — The owner adopts product pillars

Date: 2026-12-02. State: resolved (decisions recorded; nothing built). Related: [PILLARS.md](../PILLARS.md), [D052](D052-plugin-platform-direction.md), [D065](D065-owner-requests-interface-redesign.md), [D067](D067-owner-pin.md).

## Owner decision

While discussing where InfraWerf could go next, the owner asked for the product to rest on a small set of pillars, and answered the open questions:

- **Pillars become a repository document that tickets must cite.** Discussion of a pillar is allowed whenever it is needed, as long as the weight of a change is clearly understood. [PILLARS.md](../PILLARS.md) defines three weights (clarify, interpret, amend) and what each requires.
- **Multi-user.** The system should be set up so it can have multi-user configuration.
- **The map is the home screen** and should clearly show the current state of the system.
- **Safety is a default, not a hard barrier.** In the owner's words: "Safety is important, but it should be a config default, not a hard barrier."

## What this means

- The seven pillars are P1 map and truthful state, P2 defaults first, P3 building blocks, P4 nothing invisible, P5 progressive depth, P6 layered configuration, P7 more than one person. The earlier draft had "show state before detail" as its own pillar; it is now part of P1, and multi-user became P7.
- From T068, every ticket cites pillars. The tracker check enforces it. Existing tickets are not retrofitted.
- "Safety is a default" widens what plugin and policy tickets may propose. It does not change what is built today. [F20](../features/F20-plugin-permissions.md) and the exclusions in [F26](../features/F26-plugin-api-gaps.md) still describe the current behaviour until a ticket changes them under P2.
- Multi-user is a direction, not a design. Today there is one owner and one PIN ([D067](D067-owner-pin.md)).

## Confirmed on 2026-12-02

- **Policy changes stay with the owner.** A plugin cannot edit the policy that limits it, and changing policy needs the owner's PIN. The owner confirmed this after it was proposed. Without it, loosening a rule would mean nothing, so tickets may rely on it. Under P2 it is the one thing about policy that is not itself a setting.

## Proposed, not yet decided

- **Plugin trust levels** (sandboxed, trusted, owner) and policy profiles (strict, balanced, open) were suggested as the shape of P2. Neither is chosen.

## Multi-user answers, 2026-12-02

The owner answered the three open multi-user questions, and chose to leave trust levels for later:

- **Shared configuration lives on a headless server.** The core runs as a service with one shared database, and the desktop app is one client of it. This is the direction, not a built feature. It also gives jobs a place to run with the app closed, which [F24](../features/F24-plugin-logic-automation.md) leaves open.
- **Identities: local accounts and OIDC both.** The first version supports accounts held in the workspace and sign-in through an identity provider. A single-owner install still needs neither (P7).
- **Shared by default, with a person overriding only where permitted:** policy and permissions (changed only by the owner), the map layout and server list, theme, look and density, and plugins with their settings. In practice a plugin is installed for everyone and enabled per person, and a person's theme is their own unless the workspace sets a house style.
- **Plugin trust levels and policy profiles stay proposed.** They will be settled when the policy-object ticket is written, so the decision rests on real code.

## Server answers, 2026-12-02

The owner settled the four questions the multi-user answers left open:

- **Offline use:** the local workspace stays usable. The app can run alone with no server. When it has a server it syncs shared settings, and the map shows a clear offline state when the server is unreachable (P1).
- **PIN and accounts:** each person has their own PIN for hiding details and protected views ([D067](D067-owner-pin.md)). Changing policy needs a separate check using the owner's PIN, as confirmed above.
- **Migration:** a guided import turns an existing single-owner workspace into the first user and first workspace of a server, and makes that person the owner. The local copy stays as a backup until the owner removes it.
- **Server review:** a written threat model and a decision record come before any code or any activated ticket. They cover what the server exposes, how people authenticate, how SSH keys and secrets stay off it, and what happens if it is breached. An independent review is not required by this decision.

## Still open

- **How the desktop app talks to the server:** the transport and how conflicts between local and shared settings are resolved.
- **The threat model itself,** which is the first piece of work for the server.
- **Trust levels and policy profiles** (above), settled with the policy-object ticket.

## Follow-up

No scope or ticket was created. A first scope would most likely cover (1) moving the existing safety rules behind a policy object that behaves exactly as today, (2) moving built-in tabs onto the registries, and (3) a layered settings store. Each needs the owner's activation.
