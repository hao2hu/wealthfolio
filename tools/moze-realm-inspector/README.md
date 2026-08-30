# Moze Realm Inspector

Read-only inventory tool for Moze Realm backups. It copies the supplied Realm
file to a temporary directory before opening it, prints only schema metadata and
row counts, and excludes cloud, device, token, backup, and preference entities.

Build it on macOS (the script downloads and verifies Realm Cocoa 20.0.5):

```sh
tools/moze-realm-inspector/build.sh
```

Then inspect a backup:

```sh
tools/moze-realm-inspector/.build/moze-realm-inspector \
  --schema --moze-usage /path/to/moze.realm
```

To create a relationship-aware representative neutral bundle, write it under the
ignored migration output directory:

```sh
mkdir -p tools/moze-migration/output
tools/moze-realm-inspector/.build/moze-realm-inspector \
  --extract-neutral tools/moze-migration/output/realm-pilot.json \
  --limit 20 \
  /path/to/moze.realm
```

The extractor refuses to overwrite an existing output file. The limit is a
balanced filler target after structural coverage; it is not a quota for every
currency. Reward currencies share one Points stratum so near-identical point
records do not dominate the sample. Direct record targets, transfer
counterparts, up to two generated schedule occurrences, and bounded
related-group examples may increase the final record count. Expansion is capped
at 256 records and reports whether it was truncated.

The tool never prints record values. `--moze-usage` adds aggregate event-type
and record-relationship counts, while `--schema` adds property metadata. Use its
JSON output to decide which Moze features are actually represented before
designing an importer. `--extract-neutral` is the sole value-emitting mode; it
writes values only to the requested local file while stdout contains aggregate
selection metadata. The bundle preserves raw enum values and relationship IDs
without assigning undocumented meanings.
