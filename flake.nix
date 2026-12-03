{
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    self,
    nixpkgs,
    rust-overlay,
  }: let
    inherit (nixpkgs) lib;

    forEachSystem = fn: lib.genAttrs lib.systems.flakeExposed (system: fn system nixpkgs.legacyPackages.${system});
  in {
    formatter = forEachSystem (_: pkgs: let
      rustfmt' = pkgs.rustfmt.override {asNightly = true;};
    in
      pkgs.writeShellApplication {
        name = "fmt";
        runtimeInputs = builtins.attrValues {
          inherit (pkgs) alejandra fd cargo leptosfmt;
          inherit rustfmt';
        };
        text = ''
          fd "$@" -t f -e nix -X alejandra -q '{}'
          fd "$@" -t f -e rs -X leptosfmt -q '{}'
          cargo fmt --all
        '';
      });

    checks = forEachSystem (system: pkgs: {
      formatter =
        pkgs.runCommand "fmt-check" {
          inherit self;
          formatter = lib.getExe self.formatter.${system};
        } ''
          cp -r --no-preserve=all $self $out
          cd $out
          $formatter
          diff -r $self $out
        '';
    });

    packages = forEachSystem (system: pkgs: {
      default = pkgs.callPackage ./package.nix {
        rustPlatform = pkgs.makeRustPlatform {
          inherit (pkgs) cargo;
          rustc = rust-overlay.packages.${system}.default.override {targets = ["wasm32-unknown-unknown"];};
        };
      };
    });

    devShells = forEachSystem (system: pkgs: let
      rustfmt' = pkgs.rustfmt.override {asNightly = true;};
    in {
      default = pkgs.mkShell {
        inputsFrom = builtins.attrValues self.packages.${system};
        packages = builtins.attrValues {
          inherit (pkgs) cargo-watch;
          inherit rustfmt';
          toolchain = rust-overlay.packages.${system}.default.override {
            extensions = ["clippy"];
            targets = ["wasm32-unknown-unknown"];
          };
        };
      };
    });
  };
}
