{
  description = "Mewstep for niri";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    niri = {
      url = "github:niri-wm/niri/a5920c9c3db8720074955276b87df7b1958ef9e2";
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
                "libdisplay-info-0.3.0" = "sha256-aP/ZTATArRJDxAf8vXTVBh+UFQTVungUYXk5ifr70rI=";
                "smithay-0.7.0" = "sha256-19kKXUdS/dTRBUkJJoyauS6znT0I7uQcozA5VeNTyo8=";
              };
            };
            patches = (old.patches or [ ]) ++ [ ./niri.patch ];
            postPatch = (old.postPatch or "") + ''
              cp -r ${./src}/cat{,.rs} src/
              substituteInPlace resources/niri.desktop --replace-fail 'Exec=niri-session' "Exec=$out/bin/niri-session"
              substituteInPlace resources/niri-session --replace-fail 'exec niri --session' "exec $out/bin/niri --session"
            '';
            env = (old.env or { }) // {
              NIRI_BUILD_COMMIT = "${niri.rev}-mewstep-${
                builtins.substring 0 10 (builtins.hashFile "sha256" ./src/cat/kitten.png)
              }";
            };
            passthru = (old.passthru or { }) // {
              cargoBuildNoDefaultFeatures = false;
              cargoBuildFeatures = [ ];
              upstreamRev = niri.rev;
            };
            meta = old.meta // {
              description = "niri with an animated tuxedo kitten cursor";
              license = lib.licenses.gpl3Plus;
            };
          });
        in
        {
          default = compositor;
          theme = nixpkgs.legacyPackages.${system}.runCommand "mewstep-theme" { } ''
            mkdir -p "$out/share/mewstep"
            cp ${./theme/kitten.json} "$out/share/mewstep/kitten.json"
            cp ${./src/cat/kitten.png} "$out/share/mewstep/kitten.png"
          '';
          mewstep = nixpkgs.legacyPackages.${system}.rustPlatform.buildRustPackage {
            pname = "mewstep";
            version = "0.1.0";
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./cli.rs
                ./src
                ./tests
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
