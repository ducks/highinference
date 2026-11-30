{
  description = "High Inference — open-weight model field guide";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }: let
    systems = [ "x86_64-linux" "aarch64-linux" ];
    each = nixpkgs.lib.genAttrs systems;
  in {
    packages = each (system: let pkgs = import nixpkgs { inherit system; }; in {
      default = pkgs.rustPlatform.buildRustPackage {
        pname = "highinference";
        version = "20261130.0.2";
        src = pkgs.lib.cleanSourceWith {
          src = ./.;
          filter = path: type:
            !(builtins.elem (baseNameOf path) [ "target" "var" ".git" "result" ".env" ])
            && pkgs.lib.cleanSourceFilter path type;
        };
        cargoLock.lockFile = ./Cargo.lock;
        nativeBuildInputs = [ pkgs.pkg-config ];
        postInstall = ''
          mkdir -p $out/share/highinference
          cp -r static data $out/share/highinference/
        '';
      };
    });
    devShells = each (system: let pkgs = import nixpkgs { inherit system; }; in {
      default = pkgs.mkShell {
        packages = with pkgs; [ rustc cargo rustfmt clippy pkg-config sqlite gnumake ];
        RUST_LOG = "highinference=info,tower_http=info";
      };
    });
  };
}
