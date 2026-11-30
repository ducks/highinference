# Deployment

The app needs a running Rust process and persistent SQLite storage. GitHub Pages
cannot run this stack. Pond already uses Caddy and systemd services; the proposed
module is `deploy/pond-module.nix`. It has not been imported, activated, or deployed.
Review the port against live services before deploying; 3067 is the local preview
port, not a claim that Pond's port is free.

`highinference.dev` was registered through the user's Name.com CLI on 2026-11-30
for USD 9.99, expiring 2027-11-30. Registration enabled account-default auto-renew
and privacy. DNS was not changed. Renewals were quoted at USD 22.99/year.

## Container

```sh
docker build -t highinference:local .
docker volume create highinference-data
docker run --rm -v highinference-data:/app/var highinference:local import
docker run --rm -p 127.0.0.1:3067:3000 \
  -v highinference-data:/app/var \
  -e BASE_URL=https://highinference.dev highinference:local
```

The image runs as UID 10001. Bind-mounted directories must be writable by that
UID. Migrations run on every CLI invocation, including server startup. Import
initial data explicitly; do not reimport bundled snapshots at every restart,
because that could replace newer synchronized observations with older ones.
`/healthz` reports process health; `/readyz` verifies database access. An empty
registry is a valid server state, but import before exposing the public site.

## Pond integration, after preview approval

Build/package the pinned source, add the module with its package, provision the
state directory, and run `highinference import` as its service user with the same
DATABASE_URL. Test loopback health, model pages and API. Then activate the Caddy
host and update the domain's DNS to the confirmed Pond address. Do not modify
unrelated DNS records. No credentials belong in this repository.

Use a separate systemd timer for `highinference sync` later; public HTTP requests
cannot initiate ingestion. Keep concurrency to one refresh process. Startup does
not depend on network access. The app can continue serving the last good records
when Hugging Face is unavailable.

Back up SQLite with the SQLite backup API or `sqlite3 registry.sqlite '.backup
backup.sqlite'` rather than copying only the main file while WAL is active.
Keep backups off-host and periodically restore to a separate database and run
`validate`. Preserve manual corrections in those backups. For a schema rollback,
restore the pre-migration database together with the prior binary.

Production launch remains pending user preview, package/container verification on
the target, persistent-storage backup configuration, and deployment approval.
