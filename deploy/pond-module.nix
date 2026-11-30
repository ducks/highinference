{ pkgs, ... }:
let
  image = "highinference:20261130.0.2";
  archive = pkgs.fetchurl {
    url = "https://github.com/ducks/highinference/releases/download/v20261130.0.2/highinference-20261130.0.2.tar.gz";
    hash = "sha256-qji7pvxKVBpEcl4+g/2AiYuWOocRHEGcgue73DHFj0w=";
  };
in {
  virtualisation.docker.enable = true;
  systemd.tmpfiles.rules = [
    "d /var/lib/highinference 0750 10001 10001 -"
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
      test "$(${pkgs.docker_29}/bin/docker image inspect highinference:local --format '{{.Id}}')" = sha256:c23c800b87322b9088dc39bf1405218660bb8cfc755f2d636670295b62abf7ad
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
