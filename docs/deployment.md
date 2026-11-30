# Deployment

High Inference is live at https://highinference.dev on Pond, deployed on
2026-11-30. Caddy terminates HTTPS and proxies to loopback port 3067. The
NixOS service is declared in `pond-nix/services/highinference.nix`; a copy is
kept in `deploy/pond-module.nix` here. GitHub Pages cannot run this stack.

## Deployed artifact and state

- Application source: initial commit `8afccfe` (subsequent changes document deployment).
- Container tag: `highinference:20261130.0.0`.
- Image ID: `sha256:42d0a9e17ef058e5f426b868b92949b93a6f86335ff051028604686c7fbb9f1e`.
- Image archive: `/var/lib/highinference-images/20261130.0.0.tar` on Pond.
- Database: `/var/lib/highinference/highinference.sqlite`, owned by UID 10001.
- Service: `docker-highinference.service`, managed by NixOS OCI containers.
- DNS: apex A record `199.68.196.244`, TTL 300, Name.com record 294397426.

The archive is loaded and its image ID checked by `highinference-image.service`.
It is retained on the host for reproducible restarts without registry credentials.
The initial deployment transferred the archive and explicitly imported the 16
curated real snapshots. Startup runs migrations but never reimports old snapshots.

## Verification

Public HTTPS checks passed for readiness, homepage, filtered directory, individual
model profile, HTMX asset, sitemap, taxonomy, breeders and the 16-model JSON API.
The NixOS configuration built and activated successfully. The first SQLite backup
was restored into a separate directory and validated through the application CLI.

## Backups

`highinference-backup.timer` runs at 03:00 server time. It uses SQLite's backup API
and checks integrity, writing `/var/backup/highinference/registry.sqlite`.
This is a single latest local backup, included in Pond's existing restic paths.
**Offsite credentials are not configured on Pond; offsite delivery is not active.**
Configure those using the Pond README before relying on off-host recovery.

Do not copy only the live main SQLite file while WAL is active. Restore a backup
with the matching binary/schema; stop the application before replacing live state.

## Updating the deployment

1. Run `make check` and build the container with `make container`.
2. Record its image ID and export with `docker save highinference:local -o IMAGE.tar`.
3. Update the version, archive path and expected image ID in the Pond module.
   Keep this repository's module copy consistent.
4. Transfer the archive to its declared location on Pond, owned by root, mode 0600.
5. Back up SQLite and `/etc/nixos`, then deploy the reviewed Pond module and import.
6. Run `sudo nixos-rebuild build`, then `sudo nixos-rebuild switch` on Pond.
7. Check `/readyz`, a model profile and `/api/v1/models` over public HTTPS; commit,
   merge and push the matching Pond configuration.

Initial database import is a one-time bootstrap operation. For metadata refresh,
run `sudo docker exec highinference highinference sync`. No refresh timer is enabled
yet. HTTP requests cannot trigger ingestion. Preserve manual overrides and backups.

The previous system configuration was saved at
`/etc/nixos.before-highinference-20261130`; the preceding NixOS system generation
remains available for rollback. A rollback that predates this service removes the
site from Caddy; persistent database and archive files remain on disk.

## Local container

```sh
docker build -t highinference:local .
docker volume create highinference-data
docker run --rm -v highinference-data:/app/var highinference:local import
docker run --rm -p 127.0.0.1:3067:3000 \
  -v highinference-data:/app/var \
  -e BASE_URL=http://127.0.0.1:3067 highinference:local
```

The image runs as UID 10001. Bind-mounted directories must be writable by that
UID. `/healthz` reports process health and `/readyz` checks database access.

The domain was registered through Name.com for USD 9.99 on 2026-11-30, expiring
2027-11-30, with auto-renew and privacy enabled. Renewal was quoted at USD 22.99/year.
