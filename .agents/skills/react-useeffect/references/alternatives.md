# Alternatives to React Effects

## Calculate during rendering

Use this for values completely determined by current props and state:

```tsx
const selected = items.find((item) => item.id === selectedId) ?? null;
const isValid = firstName.length > 0 && lastName.length > 0;
```

## Memoize measured expensive work

Use `useMemo` for a pure calculation only when it is measurably expensive or a
consumer requires stable identity:

```tsx
const visibleItems = useMemo(
  () => getFilteredItems(items, filter),
  [items, filter],
);
```

Do not use memoization as a substitute for correctness.

## Reset at an identity boundary

Use a key when all child state should reset:

```tsx
<Profile key={userId} userId={userId} />
```

## Update in the event handler

Keep state changes and consequences of the same user action together:

```tsx
function handleBuy() {
  addToCart(product);
  showNotification(`Added ${product.name}`);
}
```

## Lift or control state

When siblings need the same value, let their common parent own it. Prefer
controlled components when the parent already owns the source of truth.

## Subscribe with `useSyncExternalStore`

Use `useSyncExternalStore` for stores or browser APIs that expose subscribe and
snapshot operations. It handles React's subscription lifecycle more directly
than manually mirrored state.

## Fetch through the project data layer

Prefer an established query/cache abstraction. If an Effect is necessary,
cancel the request or ignore stale results during cleanup and expose explicit
loading and error states.
