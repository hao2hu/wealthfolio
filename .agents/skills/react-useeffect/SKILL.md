---
name: react-useeffect
description: Review or write React state synchronization, derived values, data fetching, subscriptions, and useEffect code. Use it to decide whether an Effect is necessary and select a simpler React pattern when it is not.
---

# React Effects

Treat Effects as an escape hatch for synchronizing React with an external
system. If no external system is involved, prefer rendering logic or an event
handler.

## Decision guide

| Need | Preferred approach |
| --- | --- |
| Value derived from props/state | Calculate during render |
| Expensive derived value | Calculate during render; memoize only when justified |
| Response to click/submit/drag | Event handler |
| Reset all state for a new identity | Component `key` |
| Shared state between components | Lift state to their common owner |
| External-store subscription | `useSyncExternalStore` when suitable |
| Browser/third-party synchronization | Effect with complete cleanup |
| Data fetching | Existing project query layer, or an Effect with stale-response cleanup |

## Workflow

1. Identify the external system, if any.
2. If there is none, remove the Effect and derive or update state at the event
   source.
3. If an Effect is necessary, make its dependencies complete and its cleanup
   symmetrical.
4. Avoid Effect chains; calculate the complete state transition in one event or
   reducer operation.
5. Match the repository's existing data-fetching and state-management patterns.

Read [common anti-patterns](./references/anti-patterns.md) when reviewing an
existing Effect. Read [alternatives](./references/alternatives.md) when choosing
a replacement pattern.

## Verification

- No redundant render-time state remains.
- User-action side effects occur in the responsible event handler.
- External subscriptions and asynchronous work clean up correctly.
- Relevant component/hook tests cover the changed behavior.
