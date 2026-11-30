{ pkgs, ... }:
let
  image = "highinference:20261130.0.1";
  # Provision this archive with docker save before activating the module.
  # Content: sha256:fab63c1f77343a91fbbca97cc04ce5a677232eaf2d3b71369d15ee45a899bbac
  archive = "/var/lib/highinference-images/20261130.0.1.tar";
in {
  virtualisation.docker.enable = true;
  systemd.tmpfiles.rules = [
    "d /var/lib/highinference 0750 10001 10001 -"
    "d /var/lib/highinference-images 0700 root root -"
    "d /var/backup/highinference 0700 root root -"
  ];
  systemd.services.highinference-image = {
    description = "Load the pinned High Inference image";
    requires = [ "docker.service" ];
    after = [ "docker.service" ];
    serviceConfig.Type = "oneshot";
    serviceConfig.RemainAfterExit = true;
    script = ''
      ${pkgs.docker_29}/bin/docker load -i ${archive}
      test "$(${pkgs.docker_29}/bin/docker image inspect highinference:local --format '{{.Id}}')" = sha256:fab63c1f77343a91fbbca97cc04ce5a677232eaf2d3b71369d15ee45a899bbac
      ${pkgs.docker_29}/bin/docker tag highinference:local ${image}
    '';
  };
  virtualisation.oci-containers = {
    backend = "docker";
    containers.highinference = {
      inherit image;
      ports = [ "127.0.0.1:3067:3000" ];
      volumes = [ "/var/lib/highinference:/app/var" ];
      environment = {
        BASE_URL = "https://highinference.dev";
        RUST_LOG = "highinference=info,tower_http=info";
      };
      extraOptions = [ "--pull=never" "--cap-drop=ALL" "--security-opt=no-new-privileges" ];
    };
  };
  systemd.services.docker-highinference = {
    requires = [ "highinference-image.service" ];
    after = [ "highinference-image.service" ];
  };
  services.caddy.virtualHosts."highinference.dev".extraConfig = ''
    encode zstd gzip
    reverse_proxy 127.0.0.1:3067
  '';
  systemd.services.highinference-backup = {
    description = "Consistent High Inference SQLite backup";
    serviceConfig.Type = "oneshot";
    script = ''
      umask 077
      ${pkgs.sqlite}/bin/sqlite3 /var/lib/highinference/highinference.sqlite ".backup '/var/backup/highinference/registry.sqlite'"
      test "$(${pkgs.sqlite}/bin/sqlite3 /var/backup/highinference/registry.sqlite 'PRAGMA integrity_check;')" = ok
    '';
  };
  systemd.timers.highinference-backup = {
    wantedBy = [ "timers.target" ];
    timerConfig = { OnCalendar = "*-*-* 03:00:00"; Persistent = true; };
  };
  services.restic.backups.offsite.paths = [ "/var/backup/highinference" ];
}
