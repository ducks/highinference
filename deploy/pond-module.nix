# Reviewed integration template, not imported into pond-nix or deployed.
# Call with `highinferencePackage` set to this project's flake package.
{ highinferencePackage, ... }:
{
  users.groups.highinference = {};
  users.users.highinference = {
    isSystemUser = true;
    group = "highinference";
  };
  systemd.services.highinference = {
    description = "High Inference model registry";
    after = [ "network.target" ];
    wantedBy = [ "multi-user.target" ];
    environment = {
      DATABASE_URL = "sqlite:///var/lib/highinference/registry.sqlite";
      BIND = "127.0.0.1:3067";
      BASE_URL = "https://highinference.dev";
      RUST_LOG = "highinference=info,tower_http=info";
    };
    serviceConfig = {
      User = "highinference";
      Group = "highinference";
      StateDirectory = "highinference";
      WorkingDirectory = "${highinferencePackage}/share/highinference";
      ExecStart = "${highinferencePackage}/bin/highinference serve";
      Restart = "on-failure";
      RestartSec = 5;
      NoNewPrivileges = true;
      PrivateTmp = true;
      ProtectSystem = "strict";
      ProtectHome = true;
    };
  };
  services.caddy.virtualHosts."highinference.dev".extraConfig = ''
    reverse_proxy 127.0.0.1:3067
  '';
}
