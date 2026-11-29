# Layers of the fixture

## The stack

| # | layer | blocks | may depend on |
|---|---|---|---|
| 0 | base | `shared` | layer 0 only |
| 1 | contracts | the packs of `contracts/`: `core` (`store`, `queue`); `extra` (`cache`) | 0-1 |
| 1 | low | `low` | 0-1 |
| 2 | high | `high` | 0-2 |

### Contract documents and packs

| pack | contracts |
|---|---|
| `core` | `store`, `queue` |
| `extra` | `cache` (a store with an expiry) |
