{
  description = "Mewstep for niri";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    niri = {
      url = "github:yebei199/niri/mewstep";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      niri,
    }:
    let
      inherit (nixpkgs) lib;
      # Too large for git. A new pack goes to the release of the version that first uses it.
      frames =
        pkgs:
        pkgs.fetchurl {
          name = "kitten.frames";
          url = "https://github.com/yebei199/mewstep/releases/download/v0.5.0/kitten.frames";
          hash = "sha256-LlLGpx68nMGpSV7VVV3BMwzwD3FM72MSphc6sKmT6LM=";
        };
      each = lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
      ];
    in
    {
      packages = each (
        system:
        let
          compositor = niri.packages.${system}.niri.overrideAttrs (old: {
            cargoDeps = nixpkgs.legacyPackages.${system}.rustPlatform.importCargoLock {
              lockFile = "${niri}/Cargo.lock";
              outputHashes = {
                "smithay-0.7.0" = "sha256-r05waY/EGFVaO0FqpAT/jG3G5wmS128uG9dH94JM+uo=";
              };
            };
            postPatch = (old.postPatch or "") + ''
              substituteInPlace resources/niri.desktop --replace-fail 'Exec=niri-session' "Exec=$out/bin/niri-session"
              substituteInPlace resources/niri-session --replace-fail 'exec niri --session' "exec $out/bin/niri --session"
            '';
            passthru = (old.passthru or { }) // {
              cargoBuildNoDefaultFeatures = false;
              cargoBuildFeatures = [ ];
            };
            meta = old.meta // {
              description = "niri with a socket for pointer companions";
              license = lib.licenses.gpl3Plus;
            };
          });
        in
        {
          default = compositor;
          # For a build without Nix, and for CI.
          frames = frames nixpkgs.legacyPackages.${system};
          mewstep = nixpkgs.legacyPackages.${system}.rustPlatform.buildRustPackage {
            pname = "mewstep";
            version = "0.5.0";
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./src
                ./tests
                ./theme
                ./Cargo.toml
                ./Cargo.lock
              ];
            };
            postPatch = "cp ${frames nixpkgs.legacyPackages.${system}} theme/kitten.frames";
            cargoLock.lockFile = ./Cargo.lock;
            meta.mainProgram = "mewstep";
          };
          niri = compositor;
        }
      );
      checks = each (system: {
        inherit (self.packages.${system}) niri;
        kitten = self.packages.${system}.mewstep;
      });
    };
}
