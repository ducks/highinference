# Compatibility entry point; flake.lock pins the development toolchain.
(builtins.getFlake (toString ./.)).devShells.${builtins.currentSystem}.default
