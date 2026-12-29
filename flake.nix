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
              description = "niri with animated cursor themes";
              license = lib.licenses.gpl3Plus;
            };
          });
        in
        {
          default = compositor;
          theme = nixpkgs.legacyPackages.${system}.runCommand "mewstep-theme" { } ''
            mkdir -p "$out/share/mewstep"
            cp ${./theme/kitten.json} "$out/share/mewstep/kitten.json"
            cp ${./theme/kitten.png} "$out/share/mewstep/kitten.png"
          '';
          mewstep = nixpkgs.legacyPackages.${system}.rustPlatform.buildRustPackage {
            pname = "mewstep";
            version = "0.2.0";
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./cli.rs
                ./tests
                ./theme
                ./Cargo.toml
                ./Cargo.lock
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            env.MEWSTEP_MANIFEST = "${self.packages.${system}.theme}/share/mewstep/kitten.json";
            meta.mainProgram = "mewstep";
          };
          niri = compositor;
        }
      );
      checks = each (system: {
        inherit (self.packages.${system}) niri;
        cursor = self.packages.${system}.mewstep;
      });
    };
}
