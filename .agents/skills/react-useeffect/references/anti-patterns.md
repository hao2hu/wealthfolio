# React Effect Anti-patterns

## Redundant derived state

Do not copy values derivable from props or state into another state variable via
an Effect. Calculate them during rendering:

```tsx
const fullName = `${firstName} ${lastName}`;
```

This avoids an extra render with a stale value.

## Filtering or transforming in an Effect

Transform collections during rendering. Use `useMemo` only when measurement or
referential-stability requirements justify it.

## Resetting state after a prop changes

If a new identity should create a fresh component state, put that identity in a
`key` at the parent boundary. If only part of the state changes, derive the
valid selection from a stable ID instead of storing an object that needs repair.

## Event-specific logic in an Effect

Notifications, navigation, writes, and analytics caused by a known user action
belong in that action's handler. Watching state can replay the action after a
refresh or unrelated update.

## Effect chains

Avoid Effects that update state watched by another Effect. Calculate the entire
transition in the originating event handler or reducer. Derived terminal values
should normally be calculated during rendering.

## Sending data upward through an Effect

Prefer controlled components or lift the data source to the common parent.
Parent callbacks should normally be invoked by the event that changed the
value, not by a later Effect.

## Fetching without stale-response cleanup

An Effect-based request must prevent an obsolete response from updating state
after its dependency changes or the component unmounts. Prefer the project's
existing query abstraction when one exists.

## One-time application initialization

Do not assume a mount Effect runs exactly once; React development behavior may
remount components. Initialization must be idempotent or owned by an
appropriate application/service boundary.
