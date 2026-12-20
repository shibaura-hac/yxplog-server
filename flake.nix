{
  description = "yxplog-server Rust development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
  };

  outputs = { self, nixpkgs, crane }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem = system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          craneLib = crane.mkLib pkgs;

          settingsFilter = path: _type: builtins.match ".*settings/.*\\.json$" path != null;
          src = pkgs.lib.cleanSourceWith {
            src = ./.;
            filter = path: type:
              (settingsFilter path type) || (craneLib.filterCargoSources path type);
          };

          commonArgs = {
            inherit src;
            strictDeps = true;
            buildInputs = pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin [
              pkgs.libiconv
            ];
          };

          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
          yxplog-server = craneLib.buildPackage (commonArgs // {
            inherit cargoArtifacts;
          });
        in
        {
          package = yxplog-server;

          checks = {
            inherit yxplog-server;
            yxplog-server-clippy = craneLib.cargoClippy (commonArgs // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "-p yxplog-server --all-targets -- --deny warnings";
            });
          };

          devShell = craneLib.devShell {
            checks = self.checks.${system};

            packages = with pkgs; [
              rust-analyzer
              openapi-generator-cli
              curl
            ];

            RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
          };
        };

      forAllSystems = attr:
        nixpkgs.lib.genAttrs systems (system: (perSystem system).${attr});
    in
    {
      packages = nixpkgs.lib.genAttrs systems (system: {
        default = (perSystem system).package;
      });
      checks = forAllSystems "checks";
      devShells = nixpkgs.lib.genAttrs systems (system: {
        default = (perSystem system).devShell;
      });
    };
}
